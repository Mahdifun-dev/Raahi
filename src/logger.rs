use chrono::Local;
use serde::{Deserialize, Serialize};
use std::{fs::OpenOptions, io::Write, net::SocketAddr, path::Prefix::Verbatim};

use crate::{
    request::{self, Request},
    response::Response,
};

#[derive(Deserialize, Serialize)]
pub struct RequestLog {
    pub timestamp: String,

    // request
    pub addr: String,
    pub method: String,
    pub path: String,
    pub version: String,
    pub headers: Vec<(String, String)>,
    pub body: String,

    // response
    pub status: String,
    pub response_headers: Vec<(String, String)>,
    pub response_body: String,
    pub response_size: usize,
}

impl RequestLog {
    pub fn new(request: &Request, response: &Response) -> Self {
        Self {
            timestamp: String::from(Local::now().format("%Y-%m-%d %H:%M:%S").to_string()),
            addr: String::from(&request.addr),
            method: String::from(&request.method),
            path: String::from(&request.path),
            version: String::from(&request.version),
            headers: request.headers.clone(),
            body: String::from(&request.body),
            status: String::from(&response.status),
            response_headers: response.headers.clone(),
            response_body: String::from(&response.body),
            response_size: response.body.len(),
        }
    }
}

pub fn save_log(log: &RequestLog) {
    let mut file = OpenOptions::new()
        .append(true)
        .create(true)
        .open("logs/request.json")
        .unwrap();

    let json = serde_json::to_string(&log).unwrap();

    writeln!(file, "{}", json).unwrap();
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
    if path != "/api/logs" {
        // print!("{}", log_entry);
        log_file.write_all(log_entry.as_bytes()).unwrap();
    }
}

pub fn get_json_logs() -> String {
    let content = std::fs::read_to_string("logs/request.json").unwrap_or_default();

    let logs: Vec<RequestLog> = content
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();

    serde_json::to_string(&logs).unwrap()
}
