use rayon::prelude::*;
use std::io::Read;
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

pub fn scan_ports(host: &str, start_port: u16, end_port: u16) -> Vec<(u16, Option<String>)> {
    let open_ports: Vec<u16> = (start_port..=end_port)
        .into_par_iter()
        .filter(|&port| {
            let addr: SocketAddr = format!("{}:{}", host, port)
                .parse()
                .expect("Invalid address");
            TcpStream::connect_timeout(&addr, Duration::from_millis(200)).is_ok()
        })
        .collect();

    open_ports
        .into_iter()
        .map(|port| {
            let addr: SocketAddr = format!("{}:{}", host, port).parse().unwrap();
            let banner = grab_banner(&addr);
            (port, banner)
        })
        .collect()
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
