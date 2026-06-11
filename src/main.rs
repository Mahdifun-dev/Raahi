mod request;
mod response;
mod router;
mod static_files;

use request::Request;

use std::io::Write;
use std::net::{TcpListener, TcpStream};
use std::thread;

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8000")?;
    println!("listening");

    loop {
        let (stream, _) = listener.accept()?;

        spawn_connection(stream);
    }

    Ok(())
}

fn spawn_connection(stream: TcpStream) {
    thread::spawn(move || {
        process_connection(stream);
    });
}

fn process_connection(mut stream: TcpStream) {
    let request = Request::new(&mut stream);

    let response = router::handle(&request);

    stream.write_all(response.build().as_bytes()).unwrap();
}