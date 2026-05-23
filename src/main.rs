use std::net::{TcpStream, SocketAddr};
use std::env;
use std::time::Duration;
use rayon::prelude::*;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 4 {
        eprintln!("Usage: {} <host> <start_port> <end_port>", args[0]);
        std::process::exit(1);
    }

    let host = &args[1];
    let start_port: u16 = args[2].parse().expect("Invalid start port");
    let end_port: u16 = args[3].parse().expect("Invalid end port");

    println!("Scanning {} from port {} to {}...", host, start_port, end_port);

    let open_ports: Vec<u16> = (start_port..=end_port)
        .into_par_iter()
        .filter(|&port| {
            let addr: SocketAddr = format!("{}:{}", host, port)
                .parse()
                .expect("Invalid address");
            TcpStream::connect_timeout(&addr, Duration::from_millis(200)).is_ok()
        })
        .collect();

    if open_ports.is_empty() {
        println!("No open ports found.");
    } else {
        println!("Open ports:");
        for port in open_ports {
            println!("  {} - OPEN", port);
        }
    }
}
