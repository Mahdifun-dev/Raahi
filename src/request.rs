use std::{io::Read, net::TcpStream};

pub struct Request {
    pub method: String,
    pub path: String,
    pub version: String,
}

impl Request {
    pub fn new(stream: &mut TcpStream) -> Request {
        let mut buffer = [0; 1024];
        let byte_read = stream.read(&mut buffer).unwrap();
        let request = String::from_utf8_lossy(&buffer[..byte_read]);
        let mut request_lines = request.lines();
        let mut head = request_lines.next().unwrap().split_whitespace();
        let method = head.next().unwrap().to_string();
        let req_path = head.next().unwrap().to_string();
        let version = head.next().unwrap().to_string();
        Request {
            method,
            path: req_path,
            version,
        }
    }
}
