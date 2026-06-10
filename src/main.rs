use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::fs::File;

struct Request {
    method: String,
    path: String,
    version: String,
}

struct Response {
    status: String,
    body_length: u32,
    body: String
}

impl Request {
    fn new(stream: &mut TcpStream) -> Request {
        let mut buffer = [0; 1024];
        let byte_read = stream.read(&mut buffer).unwrap();
        let request = String::from_utf8_lossy(&buffer[..byte_read]);
        let mut request_lines = request.lines();
        let mut head = request_lines.next().unwrap().split_whitespace();
        let method = head.next().unwrap().to_string();
        let req_path = head.next().unwrap().to_string();
        let version = head.next().unwrap().to_string();
        Request { method, path: req_path, version }
    }
}

impl Response {
    fn new(url_path: String) -> Response {
        let (status, body) = match url_path.as_str() {
            "/" => (String::from("200 OK"), read_static("public/index.html")),
            "/about" => (String::from("200 OK"), String::from("About Page")),
            _ => (String::from("404 Not Found"), String::from("Not found")),
        };
        Response {status, body_length: body.len() as u32, body}

    }
    fn response(&self) -> String {
        format!(
            "HTTP/1.1 {}\r\nContent-Type: text/html\r\nContent-Length: {}\r\n\r\n{}",
            self.status,
            self.body_length,
            self.body
        )
    }
}
fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8000")?;
    println!("listening");

    loop {
        let (mut stream, addr) = listener.accept()?;
        println!("New connection from {}", addr);
        let request = Request::new(&mut stream);
        println!(
            "Method: {}\nPath: {}\nVersion: {}",
            request.method, request.path, request.version
        );
        let response = Response::new(request.path);

        stream.write_all(response.response().as_bytes())?;
    }

    Ok(())
}

fn read_static(file_path: &str) -> String {
    let mut index = File::open(file_path).unwrap();
    let mut contents = String::new();
    index.read_to_string(&mut contents).unwrap();
    contents
}