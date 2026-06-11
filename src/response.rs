pub struct Response {
    pub status: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl Response {
    pub fn new(status: String, headers: Vec<(String, String)>, body: String) -> Response {
        Response {
            status,
            headers,
            body,
        }
    }
    pub fn build(&self) -> String {
        format!(
            "HTTP/1.1 {}\r\n\
            {}: {}\r\n\
             Content-Length: {}\r\n\
             \r\n\
             {}",
            self.status,
            self.headers[0].0,
            self.headers[0].1,
            self.body.len(),
            self.body
        )
    }
}
