use crate::config::Config;
use crate::logger::{RequestLog, logger, save_log};
use crate::request::Request;
use crate::router;

use std::io::Write;
use std::net::{TcpListener, TcpStream};
use std::thread;

pub struct Server {
    config: Config,
}

impl Server {
    pub fn new(config: Config) -> Server {
        Server { config }
    }
    pub fn run(&self) -> std::io::Result<()> {
        let listener = TcpListener::bind(format!("{}:{}", self.config.host, self.config.port))?;

        loop {
            let (stream, _) = listener.accept()?;
            Server::spawn_connection(stream);
        }
    }

    fn spawn_connection(stream: TcpStream) {
        thread::spawn(move || {
            Server::process_connection(stream);
        });
    }

    fn process_connection(mut stream: TcpStream) {
        let request = Request::new(&mut stream);

        let response = router::handle(&request);

        let log = RequestLog::new(&request, &response);

        if request.path != "/api/logs" {
            save_log(&log);
        }

        logger(
            stream.peer_addr().unwrap(),
            &request.method,
            &request.path,
            &response.status,
        );

        stream.write_all(response.build().as_bytes()).unwrap();
    }
}
