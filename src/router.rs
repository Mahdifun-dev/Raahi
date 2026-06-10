use crate::static_files::read_static;

pub fn route(path: &str) -> (String, String) {
    match path {
        "/" => (
            String::from("200 OK"),
            read_static("public/index.html"),
        ),

        "/about" => (
            String::from("200 OK"),
            String::from("About Page"),
        ),

        _ => (
            String::from("404 Not Found"),
            String::from("Not found"),
        ),
    }
}