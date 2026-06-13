use crate::{request::Request, response::Response, static_files::read_static};

pub fn handle(request: &Request) -> Response {
    match request.path.as_str() {
        "/" => Response::new(
            String::from("200 OK"),
            vec![(String::from("Content-Type"), String::from("text/html"))],
            read_static("public/index.html"),
        ),

        "/about" => Response::new(
            String::from("200 OK"),
            vec![(String::from("Content-Type"), String::from("text/html"))],
            read_static("public/about.html"),
        ),

        _ => Response::new(
            String::from("404 Not Found"),
            vec![(String::from("Content-Type"), String::from("text/html"))],
            read_static("public/404.html"),
        ),
    }
}
