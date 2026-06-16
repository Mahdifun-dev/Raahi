use chrono::Local;
use serde::Serialize;
use std::{fs::OpenOptions, io::Write, net::SocketAddr};

#[derive(Serialize)]
pub struct RequestLog {
    pub timestamp: String,
    pub addr: String,
    pub method: String,
    pub path: String,
    pub status: String,
}

impl RequestLog {
    pub fn new(timestamp: &str, addr: &str, method: &str, path: &str, status: &str) -> RequestLog {
        RequestLog {
            timestamp: String::from(timestamp),
            addr: String::from(addr),
            method: String::from(method),
            path: String::from(path),
            status: String::from(status),
        }
    }
}
pub fn logger(addr: SocketAddr, method: &str, path: &str, status: &str) {
    let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let mut log_file = OpenOptions::new()
        .append(true)
        .create(true)
        .open("logs/access.log")
        .unwrap();
    let log_entry = format!(
        "{} | {} | {} | {} | {}\n",
        timestamp, addr, method, path, status
    );
    print!("{}", log_entry);
    log_file.write_all(log_entry.as_bytes()).unwrap();
}

pub fn get_json_logs() -> String {
    let mut request_logs: Vec<RequestLog> = Vec::new();

    let full_log = std::fs::read_to_string("logs/access.log").unwrap_or_default();

    for line in full_log.lines() {
        let mut parts = line.split(" | ");

        let timestamp = parts.next().unwrap_or("");
        let addr = parts.next().unwrap_or("");
        let method = parts.next().unwrap_or("");
        let path = parts.next().unwrap_or("");
        let status = parts.next().unwrap_or("");

        request_logs.push(RequestLog::new(timestamp, addr, method, path, status));
    }

    serde_json::to_string(&request_logs).unwrap()
}
