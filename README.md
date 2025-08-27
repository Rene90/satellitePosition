# RINEX Navigation File Reader

A Rust-based tool for parsing GPS navigation data from RINEX files (version 2.xx) and computing satellite positions in ECEF coordinates.

## Features

- Parses RINEX navigation files (version 2.xx)
- Extracts header information including ionospheric parameters and UTC data
- Reads GPS ephemeris data for multiple satellites
- Computes satellite positions in ECEF coordinates using broadcast ephemeris
- Outputs results in JSON format

## Installation

### Prerequisites

- Rust toolchain (latest stable version recommended)
- Cargo (comes with Rust)
### Build the release version:

bash
cargo build --release
The executable will be located at target/release/navigation

# Navigate to your RINEX file directory
cd /path/to/rinex/files

# Copy the executable (if not already there)
cp /path/to/project/target/release/navigation

# Run the program
./navigation rinex.25N

## Algorithm
The tool implements the standard algorithm for calculating satellite positions from broadcast ephemeris:

Calculate corrected time relative to ephemeris reference epoch

Compute mean motion and mean anomaly

Solve Kepler's equation for eccentric anomaly using Newton-Raphson iteration

Calculate true anomaly and argument of latitude

Apply harmonic corrections for argument of latitude, radius, and inclination

Compute position in orbital plane

Transform to ECEF coordinates considering Earth rotation

##Limitations
Currently only supports GPS satellites (not GLONASS, Galileo, etc.)

Designed for RINEX version 2.xx (not tested with version 3+)

Basic error handling - may not handle all malformed RINEX files gracefully
