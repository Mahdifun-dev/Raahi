mod logger;
mod request;
mod response;
mod router;
mod static_files;
mod config;
mod server;
mod mime;

use config::Config;

use crate::server::Server;


fn main() -> std::io::Result<()> {
    let config = Config::load();
    let server = Server::new(config);
    server.run()
}
