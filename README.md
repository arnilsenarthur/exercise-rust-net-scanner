# Rust Net Scanner

A fast, secure, and feature-rich network port scanner written in Rust. This tool performs TCP port scanning with service detection, progress tracking, and concurrent scanning capabilities.

## Features

- 🚀 **High Performance**: Asynchronous scanning using Tokio runtime
- 🔍 **Service Detection**: Identifies common services running on open ports
- 📊 **Progress Tracking**: Real-time progress bar with scan statistics
- 🎨 **Colored Output**: Beautiful colored terminal output for better readability
- ⚡ **Concurrent Scanning**: Configurable concurrency for optimal performance
- 🔒 **Security Focused**: Built with security best practices in mind
- 🛠️ **CLI Friendly**: Comprehensive command-line interface with help

## Installation

### Prerequisites

- Rust 1.70+ (install from [rustup.rs](https://rustup.rs/))

### Building from Source

```bash
# Clone or download the project
cd rust-net-scanner

# Build the project
cargo build --release

# The binary will be available at target/release/rust-net-scanner
```

## Usage

### Basic Scanning

Scan ports 1-1024 on a target host:

```bash
rust-net-scanner -t 192.168.1.1
```

### Custom Port Range

Scan specific port ranges:

```bash
# Scan ports 80-443
rust-net-scanner -t example.com -s 80 -e 443

# Scan common ports only
rust-net-scanner -t localhost -s 1 -e 1000
```

### Advanced Options

```bash
# Fast scan with high concurrency (less reliable)
rust-net-scanner -t target.com -c 200 -T 500

# Quiet mode - only show open ports
rust-net-scanner -t 10.0.0.1 -q

# Slow but thorough scan
rust-net-scanner -t slow-target.com -c 10 -T 3000
```

### Command Line Options

```
A fast and secure network port scanner written in Rust

Usage: rust-net-scanner.exe [OPTIONS] --target <TARGET>

Options:
  -t, --target <TARGET>            Target host (IP address or hostname)
  -s, --start-port <START_PORT>    Start port (default: 1)
  -e, --end-port <END_PORT>        End port (default: 1024)
  -T, --timeout <TIMEOUT>          Timeout in milliseconds (default: 1000)
  -c, --concurrency <CONCURRENCY>  Number of concurrent connections (default: 100)
  -q, --quiet                      Quiet mode - only show open ports
  -h, --help                       Print help
  -V, --version                    Print version
```

## Examples

### Example 1: Basic Localhost Scan

```bash
$ rust-net-scanner -t localhost

Rust Net Scanner v0.1.0
Target: localhost
Port range: 1-1024
Timeout: 1000ms
Concurrency: 100

Scanning ports... ████████████████████████████████████████ 100%
Scan complete!

Scan Results:
==================================================
Port    Status    Service
40      Open      Unknown
135     Open      Unknown
445     Open      Unknown
902     Open      Unknown
912     Open      Unknown

5 open ports found out of 1024 scanned.
```

### Example 2: Web Server Scan

```bash
$ rust-net-scanner -t scanme.nmap.org -s 1 -e 1000

Rust Net Scanner v0.1.0
Target: scanme.nmap.org
Port range: 1-1000
Timeout: 1000ms
Concurrency: 100

Scanning ports... ████████████████████████████████████████ 100%
Scan complete!

Scan Results:
==================================================
Port    Status    Service
22      Open      SSH
80      Open      HTTP
9929    Open      Unknown
31337   Open      Unknown

4 open ports found out of 1000 scanned.
```

### Example 3: Quiet Mode

```bash
$ rust-net-scanner -t 127.0.0.1 -q -s 20 -e 25
22      Open      SSH
23      Open      Telnet
```

## Service Detection

The scanner includes built-in service detection for common ports:

| Port | Service |
|------|---------|
| 20   | FTP Data |
| 21   | FTP Control |
| 22   | SSH |
| 23   | Telnet |
| 25   | SMTP |
| 53   | DNS |
| 80   | HTTP |
| 110  | POP3 |
| 143  | IMAP |
| 443  | HTTPS |
| 993  | IMAPS |
| 995  | POP3S |
| 3306 | MySQL |
| 5432 | PostgreSQL |
| 6379 | Redis |
| And more... |

## Performance Tuning

### Concurrency
- **High (100-200)**: Fast scanning, may miss some ports due to rate limiting
- **Medium (50-100)**: Balanced performance and reliability (default)
- **Low (10-50)**: Slower but more thorough, better for restrictive networks

### Timeout
- **Low (500ms)**: Fast scans, may miss slow-responding services
- **Medium (1000ms)**: Good balance (default)
- **High (2000-5000ms)**: Thorough scans, better for high-latency networks

## Security Considerations

- **Legal Use**: Only scan networks and hosts you own or have explicit permission to scan
- **Rate Limiting**: The scanner includes concurrency controls to avoid overwhelming targets
- **Timeout Handling**: Proper timeout management prevents hanging connections
- **No Exploits**: This tool only performs port scanning, not exploitation

## Architecture

The scanner is built with modern Rust practices:

- **Async/Await**: Uses Tokio for high-performance asynchronous I/O
- **Error Handling**: Comprehensive error handling with `anyhow`
- **CLI Parsing**: Uses `clap` for robust command-line argument parsing
- **Progress Tracking**: Real-time progress bars with `indicatif`
- **Colored Output**: Terminal colors with `colored` crate

## Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Disclaimer

This tool is for educational and legitimate network administration purposes only. The author is not responsible for any misuse or damage caused by this software. Always ensure you have proper authorization before scanning any network or system.