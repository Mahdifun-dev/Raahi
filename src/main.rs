use std::net::TcpListener;
use std::io::{Read, Write};

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8000")?;
    println!("listening");
    let (mut stream, addr) = listener.accept()?;
    println!("New connection from {}", addr);
    let mut buffer = [0;1024];
    let byte_read = stream.read(&mut buffer)?; 
    let request = String::from_utf8_lossy(&buffer[..byte_read]);
    let mut request_lines = request.lines();
    let mut head = request_lines.next().unwrap().split_whitespace();
    let method = head.next().unwrap();
    let req_path = head.next().unwrap();
    let version = head.next().unwrap();
    println!("Method: {}\nPath: {}\nVersion: {}", method, req_path, version);
    match req_path {
        "/" => println!("Home page"),
        "/about" => print!("About Page"),
        _ => println!("Not found"),
    }
    let response = "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 5\r\n\r\nHello";
    stream.write_all(response.as_bytes())?;
    Ok(())
}
