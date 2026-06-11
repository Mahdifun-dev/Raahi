mod logger;
mod request;
mod response;
mod router;
mod static_files;

use logger::logger;
use request::Request;

use std::io::Write;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::thread;

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8000")?;
    println!("listening");

    loop {
        let connection = listener.accept()?;
        spawn_connection(connection);
    }

    Ok(())
}

fn spawn_connection(connection: (TcpStream, SocketAddr)) {
    thread::spawn(move || {
        process_connection(connection);
    });
}

fn process_connection((mut stream, addr): (TcpStream, SocketAddr)) {
    let request = Request::new(&mut stream);

    let response = router::handle(&request);

    logger(addr.ip(), &request.method, &request.path, &response.status);

    stream.write_all(response.build().as_bytes()).unwrap();
}
