use chrono::Local;
use std::{fs::OpenOptions, io::Write, net::SocketAddr};

use crate::{request::Request, response::Response};

pub fn logger(addr: &SocketAddr, response: &Response, request: &Request) {
    let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S");
    let mut log_file = OpenOptions::new()
        .append(true)
        .create(true)
        .open("logs/access.log")
        .unwrap();
    let log_entry = format!(
                "[{}], {}, {}, {}, {}\n",
                timestamp,
                addr.ip(),
                request.method,
                request.path,
                response.status
            );
    println!("{}", log_entry);
    log_file
        .write(
            log_entry
            .as_bytes(),
        )
        .unwrap();
}
