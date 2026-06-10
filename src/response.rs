use crate::router::route;

pub struct Response {
    pub status: String,
    pub body: String,
}

impl Response {
    pub fn new(path: &str) -> Response {
        let (status, body) = route(path);

        Response {
            status,
            body,
        }
    }

    pub fn build(&self) -> String {
        format!(
            "HTTP/1.1 {}\r\n\
             Content-Type: text/html\r\n\
             Content-Length: {}\r\n\
             \r\n\
             {}",
            self.status,
            self.body.len(),
            self.body
        )
    }
}