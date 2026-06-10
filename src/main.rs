use std::io::{Read, Write};
use std::net::TcpListener;
use std::fs::File;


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
        println!(
            "Method: {}\nPath: {}\nVersion: {}",
            method, req_path, version
        );

        
        let (status, body) = match req_path {
            "/" => ("200 OK", read_static("public/index.html")),
            "/about" => ("200 OK", String::from("About Page")),
            _ => ("404 Not Found", String::from("Not found")),
        };
        std::thread::sleep(std::time::Duration::from_secs(10));
        let response = format!(
            "HTTP/1.1 {}\r\nContent-Type: text/html\r\nContent-Length: {}\r\n\r\n{}",
            status,
            body.len(),
            body
        );
        stream.write_all(response.as_bytes())?;
    }

    Ok(())
}

fn read_static(file_path: &str) -> String {
    let mut index = File::open(file_path).unwrap();
    let mut contents = String::new();
    index.read_to_string(&mut contents).unwrap();
    contents
}