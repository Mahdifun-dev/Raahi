pub struct Response {
    pub status: String,
    pub body: String,
}

impl Response {
    pub fn new(status: String, body: String) -> Response {
        Response { status, body }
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
