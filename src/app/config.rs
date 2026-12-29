use crate::app::home::get_home;
use crate::{FinderError, FinderResult};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Config {
    root: PathBuf,
    case_sensitive: Option<bool>,
    display_size: Option<usize>,
}

const CASE_SENSITIVE: bool = true;
const DISPLAY_SIZE: usize = 10;

impl Default for Config {
    fn default() -> Self {
        Self::new()
    }
}

impl Config {
    pub fn new() -> Self {
        Self {
            root: get_home(),
            case_sensitive: None,
            display_size: None,
        }
    }

    pub fn set_root(&mut self, root: &Path) -> FinderResult<()> {
        let msg: String;
        if !root.exists() {
            msg = format!("Path {} does not exist.", root.display());
            eprintln!("\n{msg}\n");
            return Err(FinderError::NotFoundPath);
        }
        if !root.is_dir() {
            msg = format!("{} is not a directory.", root.display());
            eprintln!("\n{msg}\n");
            return Err(FinderError::NonDirPath);
        }
        self.root = root.to_path_buf();
        Ok(())
    }

    pub fn set_case(&mut self, value: bool) {
        self.case_sensitive = Some(value);
    }

    pub fn set_display(&mut self, display_size: usize) {
        self.display_size = Some(display_size);
    }

    pub fn get_root(&self) -> &Path {
        &self.root
    }

    pub fn get_case_sensitive(&self) -> bool {
        self.case_sensitive.unwrap_or(CASE_SENSITIVE)
    }

    pub fn get_display_size(&self) -> usize {
        self.display_size.unwrap_or(DISPLAY_SIZE)
    }
}
