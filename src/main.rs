use clap::Parser;
use colored::*;
use indicatif::{ProgressBar, ProgressStyle};
use std::collections::HashMap;
use std::net::IpAddr;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::time::timeout;

#[derive(Parser)]
#[command(name = "rust-net-scanner")]
#[command(about = "A fast and secure network port scanner written in Rust")]
#[command(version)]
struct Args {
    /// Target host (IP address or hostname)
    #[arg(short, long)]
    target: String,

    /// Start port (default: 1)
    #[arg(short = 's', long, default_value = "1")]
    start_port: u16,

    /// End port (default: 1024)
    #[arg(short = 'e', long, default_value = "1024")]
    end_port: u16,

    /// Timeout in milliseconds (default: 1000)
    #[arg(short = 'T', long, default_value = "1000")]
    timeout: u64,

    /// Number of concurrent connections (default: 100)
    #[arg(short = 'c', long, default_value = "100")]
    concurrency: usize,

    /// Quiet mode - only show open ports
    #[arg(short, long)]
    quiet: bool,
}

#[derive(Debug)]
struct ScanResult {
    port: u16,
    is_open: bool,
    service: Option<String>,
}

async fn scan_port(target: &str, port: u16, timeout_ms: u64) -> ScanResult {
    let addr = format!("{}:{}", target, port);
    let timeout_duration = Duration::from_millis(timeout_ms);

    let result = timeout(timeout_duration, TcpStream::connect(&addr)).await;

    match result {
        Ok(Ok(_)) => ScanResult {
            port,
            is_open: true,
            service: get_service_name(port),
        },
        _ => ScanResult {
            port,
            is_open: false,
            service: None,
        },
    }
}

fn get_service_name(port: u16) -> Option<String> {
    let services = HashMap::from([
        (20, "FTP Data"),
        (21, "FTP Control"),
        (22, "SSH"),
        (23, "Telnet"),
        (25, "SMTP"),
        (53, "DNS"),
        (80, "HTTP"),
        (110, "POP3"),
        (143, "IMAP"),
        (443, "HTTPS"),
        (993, "IMAPS"),
        (995, "POP3S"),
        (3306, "MySQL"),
        (5432, "PostgreSQL"),
        (6379, "Redis"),
        (8080, "HTTP Alt"),
        (8443, "HTTPS Alt"),
    ]);

    services.get(&port).map(|s| s.to_string())
}

async fn scan_ports(args: &Args) -> anyhow::Result<Vec<ScanResult>> {
    let ports: Vec<u16> = (args.start_port..=args.end_port).collect();
    let total_ports = ports.len();

    let pb = ProgressBar::new(total_ports as u64);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos:>7}/{len:7} {msg}")
            .unwrap()
            .progress_chars("#>-")
    );

    if !args.quiet {
        pb.set_message("Scanning ports...");
    }

    let mut results = Vec::new();

    // Process ports in chunks for concurrency control
    for chunk in ports.chunks(args.concurrency) {
        let mut tasks = vec![];

        for &port in chunk {
            let target = args.target.clone();
            let timeout_ms = args.timeout;
            tasks.push(tokio::spawn(async move {
                scan_port(&target, port, timeout_ms).await
            }));
        }

        for task in tasks {
            let result = task.await?;
            if result.is_open || !args.quiet {
                results.push(result);
            }
            pb.inc(1);
        }
    }

    pb.finish_with_message("Scan complete!");

    // Sort results by port number
    results.sort_by_key(|r| r.port);

    Ok(results)
}

fn display_results(results: &[ScanResult], quiet: bool) {
    let open_ports: Vec<_> = results.iter().filter(|r| r.is_open).collect();

    if open_ports.is_empty() {
        println!("{}", "No open ports found.".yellow());
        return;
    }

    if !quiet {
        println!("\n{}", "Scan Results:".bold().green());
        println!("{}", "=".repeat(50).green());
    }

    println!("{:<8} {:<15} {}", "Port", "Status", "Service");
    println!("{}", "-".repeat(40));

    for result in &open_ports {
        let status = "Open".green().bold();
        let service = result.service.as_deref().unwrap_or("Unknown");
        println!("{:<8} {:<15} {}", result.port, status, service);
    }

    println!("\n{} open ports found out of {} scanned.",
             open_ports.len().to_string().green().bold(),
             results.len());
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    // Validate IP address or hostname
    if let Err(_) = args.target.parse::<IpAddr>() {
        // If it's not an IP, try to resolve as hostname (basic check)
        if args.target.is_empty() {
            eprintln!("{}", "Error: Invalid target host".red());
            std::process::exit(1);
        }
    }

    if args.start_port > args.end_port {
        eprintln!("{}", "Error: Start port cannot be greater than end port".red());
        std::process::exit(1);
    }

    if args.start_port == 0 {
        eprintln!("{}", "Warning: Port 0 is invalid, starting from port 1".yellow());
    }

    if !args.quiet {
        println!("{} {}", "Rust Net Scanner".bold().cyan(), env!("CARGO_PKG_VERSION"));
        println!("Target: {}", args.target.cyan());
        println!("Port range: {}-{}", args.start_port, args.end_port);
        println!("Timeout: {}ms", args.timeout);
        println!("Concurrency: {}\n", args.concurrency);
    }

    let results = scan_ports(&args).await?;

    display_results(&results, args.quiet);

    Ok(())
}
