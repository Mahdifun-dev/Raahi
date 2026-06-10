use std::io::{Read, Write};
use std::net::TcpListener;

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8000")?;
    println!("listening");

    loop {
        let (mut stream, addr) = listener.accept()?;
        println!("New connection from {}", addr);
        let mut buffer = [0; 1024];
        let byte_read = stream.read(&mut buffer)?;
        let request = String::from_utf8_lossy(&buffer[..byte_read]);
        let mut request_lines = request.lines();
        let mut head = request_lines.next().unwrap().split_whitespace();
        let method = head.next().unwrap();
        let req_path = head.next().unwrap();
        let version = head.next().unwrap();
        let mut status = String::new();
        println!(
            "Method: {}\nPath: {}\nVersion: {}",
            method, req_path, version
        );
        let (status, body) = match req_path {
            "/" => ("200 OK", "Home page"),
            "/about" => ("200 OK", "About Page"),
            _ => ("404 Not Found", "Not found"),
        };
        let response = format!(
            "HTTP/1.1 {}\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}",
            status,
            body.len(),
            body
        );
        stream.write_all(response.as_bytes())?;
    }

    Ok(())
}
