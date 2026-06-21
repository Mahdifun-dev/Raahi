use std::{fs::{ read_to_string}};


use serde::Deserialize;

#[derive(Deserialize)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub static_dir: String,
    pub server_name: String,
}
impl Config {
    pub fn load() -> Config {
        let config_text = read_to_string("config.toml").unwrap();
        let config: Config = toml::from_str(&config_text).unwrap();
        config
    }
}