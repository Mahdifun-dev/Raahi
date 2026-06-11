use chrono::Local;
use std::{fs::OpenOptions, io::Write, net::IpAddr};

pub fn logger(addr: IpAddr, method: &String, path: &String, status: &String) {
    let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S");
    let mut log_file = OpenOptions::new()
        .append(true)
        .create(true)
        .open("logs/access.log")
        .unwrap();
    let log_entry = format!(
        "[{}], {}, {}, {}, {}\n",
        timestamp, addr, method, path, status
    );
    print!("{}", log_entry);
    log_file.write_all(log_entry.as_bytes()).unwrap();
}
