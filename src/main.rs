use std::net::TcpListener;
use std::io::Read;

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8000")?;
    println!("listening");
    let (mut stream, addr) = listener.accept()?;
    println!("New connection from {}", addr);
    let mut buffer = [0;1024];
    let byte_read = stream.read(&mut buffer)?; 
    println!("{}", String::from_utf8_lossy(&buffer[..byte_read]));
    Ok(())
}
