use crate::{
    logger::get_json_logs, mime::get_content_type, request::Request, response::Response,
    static_files::read_static,
};

pub fn handle(request: &Request) -> Response {
    match request.path.as_str() {
        "/" => Response::new(
            String::from("200 OK"),
            vec![(
                String::from("Content-Type"),
                String::from(get_content_type("public/index.html")),
            )],
            read_static("public/index.html"),
        ),

        "/about" => Response::new(
            String::from("200 OK"),
            vec![(
                String::from("Content-Type"),
                String::from(get_content_type("public/about.html")),
            )],
            read_static("public/about.html"),
        ),

        "/dashboard" => Response::new(
            "200 OK".to_string(),
            vec![("Content-Type".to_string(), "text/html".to_string())],
            read_static("public/dashboard.html"),
        ),

        "/api/logs" => Response::new(
            String::from("200 OK"),
            vec![(
                String::from("Content-Type"),
                String::from("application/json"),
            )],
            get_json_logs().to_string(),
        ),

        _ => Response::new(
            String::from("404 Not Found"),
            vec![(
                String::from("Content-Type"),
                String::from(get_content_type("public/404.html")),
            )],
            read_static("public/404.html"),
        ),
    }
}
