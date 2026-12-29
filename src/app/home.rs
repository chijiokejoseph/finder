use std::env;
use std::path::PathBuf;

pub fn get_home() -> PathBuf {
    env::home_dir().unwrap()
}
