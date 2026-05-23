use rayon::prelude::*;
use std::env;
use std::io::Read;
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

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

    let open_ports: Vec<u16> = (start_port..=end_port)
        .into_par_iter()
        .filter(|&port| {
            let addr: SocketAddr = format!("{}:{}", host, port)
                .parse()
                .expect("Invalid address");
            TcpStream::connect_timeout(&addr, Duration::from_millis(200)).is_ok()
        })
        .collect();

    for port in open_ports {
        let addr: SocketAddr = format!("{}:{}", host, port).parse().unwrap();
        let banner = grab_banner(&addr);
        match banner {
            Some(b) => println!("  {} - OPEN | {}", port, b),
            None => println!("  {} - OPEN | No banner", port),
        }
    }
}

fn grab_banner(addr: &SocketAddr) -> Option<String> {
    let mut stream = TcpStream::connect_timeout(addr, Duration::from_millis(200)).ok()?;
    stream
        .set_read_timeout(Some(Duration::from_millis(200)))
        .ok()?;

    let mut buffer = [0u8; 1024];
    match stream.read(&mut buffer) {
        Ok(n) if n > 0 => {
            let banner = String::from_utf8_lossy(&buffer[..n]).trim().to_string();
            Some(banner)
        }
        _ => None,
    }
}
