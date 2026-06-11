use std::net::SocketAddr;

use crate::{request::{Request}, response::{Response}};

pub fn logger(addr: &SocketAddr, response: &Response, request: &Request) {
    println!("{} {} {} {}",
        addr.ip(), request.method, request.path, response.status);
}
