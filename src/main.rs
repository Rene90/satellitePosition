// Cargo.toml (ejemplo)
// [package]
// name = "rinex_nav_reader"
// version = "0.1.0"
// edition = "2021"
// 
// [dependencies]
// anyhow = "1"
// serde = { version = "1", features = ["derive"] }
// serde_json = "1"
// chrono = { version = "0.4", features = ["serde"] }

use anyhow::{anyhow, Context, Result};
use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use serde::Serialize;
use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};

#[derive(Debug, Serialize, Default, Clone)]
struct IonoAlpha([f64; 4]);
#[derive(Debug, Serialize, Default, Clone)]
struct IonoBeta([f64; 4]);

#[derive(Debug, Serialize, Default, Clone)]
struct UtcDelta {
    a0: f64,
    a1: f64,
    t: i32, // reference time of week (s)
    w: i32, // reference week
}

#[derive(Debug, Serialize, Default, Clone)]
struct RinexHeader {
    version: String,
    run_by: Option<String>,
    date_utc: Option<String>,
    ion_alpha: Option<IonoAlpha>,
    ion_beta: Option<IonoBeta>,
    utc_delta: Option<UtcDelta>,
    leap_seconds: Option<i32>,
}

#[derive(Debug, Serialize, Clone, Default)]
struct GpsEphemeris {
    prn: u8,
    epoch: NaiveDateTime, // toc (clock data reference)
    // Line 1 (SV clock)
    af0: f64,
    af1: f64,
    af2: f64,
    // Line 2
    iode: f64,
    crs: f64,
    delta_n: f64,
    m0: f64,
    // Line 3
    cuc: f64,
    e: f64,
    cus: f64,
    sqrt_a: f64,
    // Line 4
    toe: f64,     // [s]
    cic: f64,
    omega0: f64,  // Ω0
    cis: f64,
    // Line 5
    i0: f64,
    crc: f64,
    omega: f64,   // ω (argument of perigee)
    omegadot: f64,// Ωdot
    // Line 6
    idot: f64,
    codes_l2: f64,  // (RINEX 2.11)
    gps_week: i32,
    l2p_flag: f64,
    // Line 7
    sv_accuracy: f64, // URA
    sv_health: f64,
    tgd: f64,
    iodc: f64,
    // Line 8
    transmission_time: f64, // [s of week]
    fit_interval: Option<f64>,
}

#[derive(Debug, Serialize)]
struct RinexNav {
    header: RinexHeader,
    ephemerides: Vec<GpsEphemeris>,
}



/// Calcula la posición ECEF del satélite a partir de efemérides y un tiempo dado en segundos GPS
fn sat_position_ecef(eph: &GpsEphemeris, t_gps: f64) -> (f64, f64, f64) {
    const MU: f64 = 3.986005e14;        // [m^3/s^2] Constante gravitacional de la Tierra
    const OMEGA_E_DOT: f64 = 7.2921151467e-5; // [rad/s] Velocidad angular de la Tierra
    // Semieje mayor
    let a = eph.sqrt_a * eph.sqrt_a;

    // Tiempo corregido
    let mut tk = t_gps - eph.toe;
    if tk > 302400.0 {
        tk -= 604800.0;
    } else if tk < -302400.0 {
        tk += 604800.0;
    }

    // Movimiento medio
    let n0 = (MU / a.powi(3)).sqrt();
    let n = n0 + eph.delta_n;

    // Anomalía media
    let m = eph.m0 + n * tk;

    // Resolver la anomalía excéntrica con iteración de Newton-Raphson
    let mut e_anom = m;
    for _ in 0..10 {
        let f = e_anom - eph.e * e_anom.sin() - m;
        let f_prime = 1.0 - eph.e * e_anom.cos();
        e_anom -= f / f_prime;
    }

    // Anomalía verdadera
    let v = ((1.0 - eph.e.powi(2)).sqrt() * e_anom.sin()).atan2(e_anom.cos() - eph.e);

    // Argumento del perigeo corregido
    let phi = v + eph.omega;

    // Correcciones armónicas
    let du = eph.cus * (2.0 * phi).sin() + eph.cuc * (2.0 * phi).cos();
    let dr = eph.crs * (2.0 * phi).sin() + eph.crc * (2.0 * phi).cos();
    let di = eph.cis * (2.0 * phi).sin() + eph.cic * (2.0 * phi).cos();

    // Argumento corregido, radio y inclinación
    let u = phi + du;
    let r = a * (1.0 - eph.e * e_anom.cos()) + dr;
    let i = eph.i0 + di + eph.idot * tk;

    // Posición orbital
    let x_orb = r * u.cos();
    let y_orb = r * u.sin();

    // Nodo ascendente corregido
    let omega = eph.omega0 + (eph.omegadot - OMEGA_E_DOT) * tk - OMEGA_E_DOT * eph.toe;

    // Coordenadas ECEF
    let x = x_orb * omega.cos() - y_orb * omega.sin() * i.cos();
    let y = x_orb * omega.sin() + y_orb * omega.cos() * i.cos();
    let z = y_orb * i.sin();

    (x, y, z)
}

fn main() -> Result<()> {
    
    let path = env::args().nth(1).ok_or_else(|| {
        anyhow!("uso: rinex_nav_reader <ruta_al_archivo_RINEX_nav>")
    })?;

    let f = File::open(&path).with_context(|| format!("no pude abrir {}", path))?;
    let mut rdr = BufReader::new(f).lines();

    // === HEADER ===
    let mut header = RinexHeader::default();
    let mut in_header = true;
    while let Some(line) = rdr.next() {
        let line = line?;
        let tag = if line.len() >= 60 { &line[60..] } else { "" };

        if tag.contains("RINEX VERSION / TYPE") {
            header.version = line[0..20].trim().to_string();
        } else if tag.contains("PGM / RUN BY / DATE") {
            header.run_by = Some(line[20..40].trim().to_string());
            header.date_utc = Some(line[40..60].trim().to_string());
        } else if tag.contains("ION ALPHA") {
            header.ion_alpha = Some(IonoAlpha(parse_four_floats_renorm(&line[0..60])?));
        } else if tag.contains("ION BETA") {
            header.ion_beta = Some(IonoBeta(parse_four_floats_renorm(&line[0..60])?));
        } else if tag.contains("DELTA-UTC") {
            // A0, A1, T, W
            let fields = split_15(&line[0..60]);
            println!("a0");
            let a0 = parse_float(&fields[0])?;
            let a1 = parse_float(&fields[1])?;
            let t = parse_float(&fields[2])? as i32;
            let w = parse_float(&fields[3])? as i32;
            header.utc_delta = Some(UtcDelta { a0, a1, t, w });
        } else if tag.contains("LEAP SECONDS") {
            header.leap_seconds = line[0..6].trim().parse::<i32>().ok();
        } else if tag.contains("END OF HEADER") {
            in_header = false;
            break;
        }
    }

    if in_header {
        return Err(anyhow!("No se encontró 'END OF HEADER'"));
    }

    // === BODY: ephemerides ===
    let mut ephs: Vec<GpsEphemeris> = Vec::new();

    loop {
        // Cada bloque tiene 8 líneas
        let l1 = match rdr.next() { Some(Ok(s)) => s, Some(Err(e)) => return Err(e.into()), None => break };
        if l1.trim().is_empty() { continue; }

        // Línea 1: PRN, epoch (yy mm dd hh mm ss), af0, af1, af2
        let prn = l1[0..2].trim().parse::<u8>().context("PRN inválido")?;
        // Campos de fecha-hora están en columnas fijas (RINEX 2.xx)
        // 3-5: year(2), 6-8: month, 9-11: day, 12-14: hour, 15-17: min, 18-22: sec
        let yy = l1[3..5].trim().parse::<i32>()?;
        let year = if yy >= 80 { 1900 + yy } else { 2000 + yy };
        let month = l1[6..8].trim().parse::<u32>()?;
        let day = l1[9..11].trim().parse::<u32>()?;
        let hour = l1[12..14].trim().parse::<u32>()?;
        let minute = l1[15..17].trim().parse::<u32>()?;
        let sec_f = l1[18..22].trim().parse::<f64>().unwrap_or(0.0);
        let sec = sec_f.trunc() as u32;

        let date = NaiveDate::from_ymd_opt(year, month, day)
            .ok_or_else(|| anyhow!("fecha inválida en línea 1"))?;
        let time = NaiveTime::from_hms_opt(hour, minute, sec)
            .ok_or_else(|| anyhow!("hora inválida en línea 1"))?;
        let toc = NaiveDateTime::new(date, time);

        let nums1 = split_15(&l1[22..]);
        println!("af1");
        let af0 = parse_float(nums1.get(0).unwrap_or(&"".to_string()))?;
        let af1 = parse_float(nums1.get(1).unwrap_or(&"".to_string()))?;
        let af2 = parse_float(nums1.get(2).unwrap_or(&"".to_string()))?;

        // Leer siguientes 7 líneas
        let l2 = rdr.next().ok_or_else(|| anyhow!("falta línea 2"))??;
        let l3 = rdr.next().ok_or_else(|| anyhow!("falta línea 3"))??;
        let l4 = rdr.next().ok_or_else(|| anyhow!("falta línea 4"))??;
        let l5 = rdr.next().ok_or_else(|| anyhow!("falta línea 5"))??;
        let l6 = rdr.next().ok_or_else(|| anyhow!("falta línea 6"))??;
        let l7 = rdr.next().ok_or_else(|| anyhow!("falta línea 7"))??;
        let l8 = rdr.next().ok_or_else(|| anyhow!("falta línea 8"))??;

        let f2 = map_floats(&l2)?;
        let f3 = map_floats(&l3)?;
        let f4 = map_floats(&l4)?;
        let f5 = map_floats(&l5)?;
        let f6 = map_floats(&l6)?;
        let f7 = map_floats(&l7)?;
        let f8 = map_floats(&l8)?;

        let eph = GpsEphemeris {
            prn,
            epoch: toc,
            af0, af1, af2,
            iode: f2[0],
            crs: f2[1],
            delta_n: f2[2],
            m0: f2[3],
            cuc: f3[0],
            e: f3[1],
            cus: f3[2],
            sqrt_a: f3[3],
            toe: f4[0],
            cic: f4[1],
            omega0: f4[2],
            cis: f4[3],
            i0: f5[0],
            crc: f5[1],
            omega: f5[2],
            omegadot: f5[3],
            idot: f6[0],
            codes_l2: f6[1],
            gps_week: f6[2] as i32,
            l2p_flag: f6[3],
            sv_accuracy: f7[0],
            sv_health: f7[1],
            tgd: f7[2],
            iodc: f7[3],
            transmission_time: f8[0],
            fit_interval: if f8.len() > 1 { Some(f8[1]) } else { None },
        };

        ephs.push(eph);
    }
    let t_gps = 496860.0;
    let nav = RinexNav { header, ephemerides: ephs };
    for eph in &nav.ephemerides {
        let (x, y, z) = sat_position_ecef(eph, t_gps);
        println!("Satélite numero: ({})", eph.prn);
        println!("Satélite posición: ({}, {}, {})", x, y, z);
    }
    ///println!("{}", serde_json::to_string_pretty(&nav)?);
    Ok(())
}
fn split_15(s: &str) -> Vec<String> {
    s.split_whitespace()
        .map(|s| s.to_string())
        .collect()
}
/// Divide una línea (0..=60) en campos de 19 chars (RINEX 2.x)
fn split_19(s: &str) -> Vec<String> {
    let mut v = Vec::new();
    let mut i = 0usize;
    let bytes = s.as_bytes();
    while i < s.len() {
        let end = (i + 19).min(s.len());
        let chunk = &bytes[i..end];
        v.push(String::from_utf8_lossy(chunk).to_string());
        i += 19;
    }
    v.into_iter().map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect()
}

/// Parseo robusto de float: convierte 'D' a 'E', tolera espacios
fn parse_float(tok: &str) -> Result<f64> {
    let t = tok.replace('D', "E").replace('d', "E");
    t.trim().parse::<f64>().map_err(|e| anyhow!("no pude parsear float '{}': {}", tok, e))
}

/// Para líneas con 4 floats en 0..60 (IONO ALPHA/BETA)
fn parse_four_floats_renorm(s: &str) -> Result<[f64; 4]> {
    
    ///let v = split_19(s);

    let v= split_15(s);
    println!("{}", &v[0]);
    if v.len() < 4 {
        return Err(anyhow!("se esperaban 4 campos, obtuve {}", v.len()));
    }
    Ok([
        parse_float(&v[0])?,
        parse_float(&v[1])?,
        parse_float(&v[2])?,
        parse_float(&v[3])?,
    ])
}

/// Convierte una línea de efemérides a 4 floats (o más si vienen 2 en la 8va)
fn map_floats(line: &str) -> Result<Vec<f64>> {
    // En RINEX 2.x, los valores están en columnas 4..=60 (pero tomamos desde 0 y split_19 se encarga).
    let fields = split_15(&line[0..line.len().min(80)]);
    let mut out = Vec::new();
    for f in fields {
        out.push(parse_float(&f)?);
    }
    Ok(out)
}

