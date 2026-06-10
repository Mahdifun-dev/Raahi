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
        let response = match req_path {
            "/" => String::from("Home page"),
            "/about" => String::from("About Page"),
            _ => String::from("Not found"),
        };
        if response == "Not found" {
            status = String::from("404 Not Found");
        } else {
            status = String::from("200 OK");
        }
        let response = format!(
            "HTTP/1.1 {}\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}",
            status,
            response.len(),
            response
        );
        stream.write_all(response.as_bytes())?;
    }

    Ok(())
}
