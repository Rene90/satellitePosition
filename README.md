RINEX Navigation File Reader
A Rust-based tool for parsing GPS navigation data from RINEX files (version 2.xx) and computing satellite positions in ECEF coordinates.

Features
Parses RINEX navigation files (version 2.xx)

Extracts header information including ionospheric parameters and UTC data

Reads GPS ephemeris data for multiple satellites

Computes satellite positions in ECEF coordinates using broadcast ephemeris

Outputs results in JSON format

Installation
Prerequisites
Rust toolchain (latest stable version recommended)

Cargo (comes with Rust)

Building from Source
Clone the repository:

bash
git clone <your-repo-url>
cd rinex_nav_reader
Build the release version:

bash
cargo build --release
The executable will be located at target/release/rinex_nav_reader

Usage
Basic Usage
Copy the executable to the same directory as your RINEX navigation file:

bash
cp target/release/rinex_nav_reader /path/to/your/rinex/directory/
Run the program with your RINEX file:

bash
./rinex_nav_reader <path_to_rinex_nav_file>
Example
bash
# Navigate to your RINEX file directory
cd /path/to/rinex/files

# Copy the executable (if not already there)
cp /path/to/project/target/release/rinex_nav_reader .

# Run the program
./rinex_nav_reader example.nav
Output
The program will output:

Satellite PRN numbers

Computed ECEF positions (X, Y, Z coordinates in meters) for each satellite at the specified GPS time

Project Structure
text
rinex_nav_reader/
├── src/
│   └── main.rs          # Main application code
├── Cargo.toml           # Project dependencies and metadata
└── README.md            # This file
Dependencies
anyhow: Flexible error handling

serde: Serialization/deserialization framework

serde_json: JSON serialization

chrono: Date and time handling

RINEX Format Support
Currently supports RINEX navigation format version 2.xx with the following features:

Header parsing (version, run date, ionospheric parameters, UTC parameters, leap seconds)

GPS ephemeris data extraction

Satellite position computation using broadcast ephemeris

Limitations
Currently only supports GPS satellites (not GLONASS, Galileo, etc.)

Designed for RINEX version 2.xx (not tested with version 3+)

Basic error handling - may not handle all malformed RINEX files gracefully

Contributing
Contributions are welcome! Please feel free to submit pull requests for:

Support for additional satellite systems

Improved error handling

Additional RINEX format features

Performance optimizations
