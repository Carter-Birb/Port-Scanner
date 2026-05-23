use chrono::Local;
use std::fs;
use std::io::Write;

pub fn save_log(host: &str, start_port: u16, end_port: u16, results: &[(u16, Option<String>)]) {
    let now = Local::now();
    let timestamp = now.format("%Y-%m-%d_%H-%M-%S").to_string();
    let filename = format!("logs/{}_{}-{}.txt", timestamp, start_port, end_port);

    fs::create_dir_all("logs").expect("Failed to create logs directory");

    let mut file = fs::File::create(&filename).expect("Failed to create log file");

    writeln!(file, "Scan Report").unwrap();
    writeln!(file, "Target:     {}", host).unwrap();
    writeln!(file, "Port Range: {}-{}", start_port, end_port).unwrap();
    writeln!(file, "Date:       {}", now.format("%Y-%m-%d %H:%M:%S")).unwrap();
    writeln!(file, "--------------------------").unwrap();

    for (port, banner) in results {
        match banner {
            Some(b) => writeln!(file, "  {} - OPEN | {}", port, b).unwrap(),
            None => writeln!(file, "  {} - OPEN | No banner", port).unwrap(),
        }
    }

    writeln!(file, "--------------------------").unwrap();
    writeln!(file, "Total open ports: {}", results.len()).unwrap();

    println!("Log saved to {}", filename);
}
