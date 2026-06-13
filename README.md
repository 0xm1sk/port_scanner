# Port Scanner

A simple TCP port scanner written in Rust.

## Features

* Scan TCP ports on a target host
* Detect open ports using TCP connections


## Usage

Build the project:

```bash
cargo build --release
```

Run the scanner:

```bash
cargo run -- 127.0.0.1
```

Or use the compiled binary:

```bash
./target/release/port_scanner 127.0.0.1
```

## How It Works

The scanner attempts to establish a TCP connection to each port within the scan range.

* Connection succeeds → port is open
* Connection fails or times out → port is closed or filtered

## Requirements

* Rust
* Cargo

## Disclaimer

Only scan systems you own or have permission to test.


