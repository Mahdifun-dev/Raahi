mod request;
mod response;
mod router;
mod static_files;

use request::Request;
use response::Response;

use std::io::Write;
use std::net::{TcpListener, TcpStream};
use std::thread;


fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8000")?;
    println!("listening");

    loop {
        let (stream, _) = listener.accept()?;
        handle_connection(stream);
    }

    Ok(())
}


fn handle_connection(stream: TcpStream) {
    thread::spawn(move || {
        let mut stream = stream;

        let request = Request::new(&mut stream);

        let response = Response::new(&request.path);

        stream
            .write_all(response.build().as_bytes())
            .unwrap();
    });
}