use crate::config::Config;
use crate::logger::logger;
use crate::request::Request;
use crate::router;



use std::io::Write;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::thread;

pub struct Server {
    config: Config,
}

impl Server {
    pub fn new(config: Config)-> Server {
        Server {
            config
        }
    }
    pub fn run(&self) -> std::io::Result<()> {
        let listener = TcpListener::bind(format!("{}:{}", self.config.host, self.config.port))?;
        
        loop {
            let connection = listener.accept()?;
            Server::spawn_connection(connection);
            
        }
    }

    fn spawn_connection(connection: (TcpStream, SocketAddr)) {
        thread::spawn(move || {
            Server::process_connection(connection);
        });
    }

    fn process_connection((mut stream, addr): (TcpStream, SocketAddr)) {
        let request = Request::new(&mut stream);

        let response = router::handle(&request);

        logger(addr.ip(), &request.method, &request.path, &response.status);

        stream.write_all(response.build().as_bytes()).unwrap();
    }
}
