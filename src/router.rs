use crate::{request::Request, response::Response, static_files::read_static, mime::get_content_type};

pub fn handle(request: &Request) -> Response {
    match request.path.as_str() {
        "/" => Response::new(
            String::from("200 OK"),
            vec![(String::from("Content-Type"), String::from(get_content_type("public/index.html")))],
            read_static("public/index.html"),
        ),

        "/about" => Response::new(
            String::from("200 OK"),
            vec![(String::from("Content-Type"), String::from(get_content_type("public/about.html")))],
            read_static("public/about.html"),
        ),

        _ => Response::new(
            String::from("404 Not Found"),
            vec![(String::from("Content-Type"), String::from(get_content_type("public/404.html")))],
            read_static("public/404.html"),
        ),
    }
}
