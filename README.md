# PortScanner

Concurrent TCP port scanner written in Rust. Uses `rayon` for parallel port checks and attempts to grab simple service banners.

## Features
- Fast, concurrent scanning using thread pool parallelism
- Banner grabbing for open ports (best-effort)
- Saves scan reports to `logs/` with timestamped filenames

## Requirements
- Rust toolchain (stable) — install from https://rustup.rs

## Build
From the project root run:

```
cargo build --release
```

## Usage
Run the scanner with three arguments: target host, start port, end port.

```
cargo run -- <host> <start_port> <end_port>
```

Example (scan common low ports on localhost):

```
cargo run -- localhost 1 1024
```

Or run the release binary once built:

```
target\release\portscanner.exe localhost 1 1024
```

The program saves a detailed report to the `logs/` directory. Example log filename format:

```
logs/YYYY-MM-DD_HH-MM-SS_<start>-<end>.txt
```

## Implementation notes
- Connection and read timeouts are 200ms (may miss slow services).
- Port checking is done by attempting a timed TCP connect; successful connects are considered open.
- Banner grabbing reads up to 1024 bytes from the service after connect.

## Dependencies
- `rayon` — parallel iterator for concurrent scanning
- `chrono` — timestamping logs

## Source
- Main entry: [src/main.rs](src/main.rs#L1)
- Scanner logic: [src/scanner.rs](src/scanner.rs#L1)
- Logger: [src/logger.rs](src/logger.rs#L1)

**Only scan hosts you own or have explicit permission to scan.**