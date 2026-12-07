use std::{io::Read, net::TcpStream};

pub struct Request {
    pub addr: String,
    pub method: String,
    pub path: String,
    pub version: String,

    pub headers: Vec<(String, String)>,

    pub body: String,
}

impl Request {
    pub fn new(stream: &mut TcpStream) -> Request {
        let mut buffer = [0; 1024];

        let byte_read = stream.read(&mut buffer).unwrap();

        let request = String::from_utf8_lossy(&buffer[..byte_read]);
        // println!("{}", request);
        let mut lines = request.lines();

        // GET / HTTP/1.1
        let first_line = lines.next().unwrap();

        let mut head = first_line.split_whitespace();

        let method = head.next().unwrap().to_string();

        let path = head.next().unwrap().to_string();

        let version = head.next().unwrap().to_string();

        let mut headers = Vec::new();

        for line in lines {
            if line.is_empty() {
                break;
            }

            if let Some((key, value)) = line.split_once(": ") {
                headers.push((key.to_string(), value.to_string()));
            }
        }

        let body = match request.split_once("\r\n\r\n") {
            Some((_, body)) => body.to_string(),

            None => String::new(),
        };

        Request {
            addr: stream.peer_addr().unwrap().to_string(),
            method,
            path,
            version,
            headers,
            body,
        }
    }
}
