mod logger;
mod scanner;

use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 4 {
        eprintln!("Usage: {} <host> <start_port> <end_port>", args[0]);
        std::process::exit(1);
    }

    let host = &args[1];
    let start_port: u16 = args[2].parse().expect("Invalid start port");
    let end_port: u16 = args[3].parse().expect("Invalid end port");

    println!(
        "Scanning {} from port {} to {}...",
        host, start_port, end_port
    );

    let results = scanner::scan_ports(host, start_port, end_port);

    for (port, banner) in &results {
        match banner {
            Some(b) => println!("  {} - OPEN | {}", port, b),
            None => println!("  {} - OPEN | No banner", port),
        }
    }

    logger::save_log(host, start_port, end_port, &results);
}
