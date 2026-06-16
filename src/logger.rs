use chrono::Local;
use std::{fs::OpenOptions, io::Write, net::SocketAddr};

pub fn logger(addr: SocketAddr, method: &str, path: &str, status: &str) {
    let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S");
    let mut log_file = OpenOptions::new()
        .append(true)
        .create(true)
        .open("logs/access.log")
        .unwrap();
    let log_entry = format!(
        "{} | {}, {} | {} | {}\n",
        timestamp, addr, method, path, status
    );
    print!("{}", log_entry);
    log_file.write_all(log_entry.as_bytes()).unwrap();
}
