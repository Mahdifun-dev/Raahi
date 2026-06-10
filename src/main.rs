use std::net::TcpListener;

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8000")?;
    let msg = listener.accept()?;
    println!("New connection from {}", msg.1);


    Ok(())
}
