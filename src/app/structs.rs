use crate::{FinderError, FinderResult};
use chrono::{DateTime, Local};
use std::fmt::{Display, Formatter};
use std::fs::DirEntry;
use std::ops::Deref;
use std::path::Path;

pub const DATE_FMT: &str = "%Y-%m-%d %H:%M:%S";
const MAX_KEY_WIDTH: usize = "Directory name".len() + 3;
const MAX_PATH_LEN: usize = 40;
pub const DISPLAY_TOTAL: usize = MAX_KEY_WIDTH + MAX_PATH_LEN + 5;
const PATH_SEP: [char; 2] = ['/', '\\'];

pub type Entries = Vec<DirEntry>;
pub type Nodes = Vec<DirNode>;
pub type EntriesRef<'a> = &'a [DirEntry];
pub type NodesRef<'a> = &'a [DirNode];

#[derive(Debug, Copy, Clone)]
pub enum DirNodeType {
    File,
    Directory,
}

impl DirNodeType {
    pub fn new(path: &Path) -> Self {
        if path.is_dir() {
            DirNodeType::Directory
        } else {
            DirNodeType::File
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            DirNodeType::File => "Filename",
            DirNodeType::Directory => "Directory name",
        }
    }

    pub fn path(&self) -> &'static str {
        match self {
            DirNodeType::File => "Filepath",
            DirNodeType::Directory => "Directory path",
        }
    }
}

impl Display for DirNodeType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                DirNodeType::File => "File 📄",
                DirNodeType::Directory => "Directory 🗃️",
            }
        )
    }
}

#[derive(Debug)]
pub struct DirNode {
    entry: DirEntry,
    r#type: DirNodeType,
    created: DateTime<Local>,
    modified: DateTime<Local>,
}

impl Deref for DirNode {
    type Target = DirEntry;
    fn deref(&self) -> &Self::Target {
        &self.entry
    }
}

fn fold(path: &Path) -> (String, char) {
    let path_str = path.display().to_string();
    let path_sep = PATH_SEP
        .iter()
        .copied()
        .find(|&c| path_str.contains(c))
        .unwrap();
    let paths = path_str.split(path_sep).collect::<Vec<_>>();
    let mut acc = String::new();
    let mut path_parts = Vec::new();
    let mut acc_len = 0;
    for &each_path in paths.iter() {
        let path_len = each_path.len();
        acc_len += path_len;
        if acc_len > MAX_PATH_LEN {
            acc_len -= path_len;
            acc = acc.trim_end_matches(path_sep).to_string();
            path_parts.push(String::from(&acc));
            acc = String::from(each_path);
        } else {
            acc.push_str(each_path);
            acc.push(path_sep);
        }
    }
    path_parts.push(acc);
    (path_parts.join(&format!("{path_sep}\n")), path_sep)
}

impl DirNode {
    pub fn build(entry: DirEntry) -> FinderResult<Self> {
        let metadata = entry.metadata().map_err(|_| FinderError::SystemError)?;
        let created = metadata.created().map_err(|_| FinderError::SystemError)?;
        let modified = metadata.modified().map_err(|_| FinderError::SystemError)?;
        let modified: DateTime<Local> = DateTime::from(modified);
        let created: DateTime<Local> = DateTime::from(created);
        Ok(Self {
            r#type: DirNodeType::new(&entry.path()),
            entry,
            created,
            modified,
        })
    }

    pub fn file_name(&self) -> Option<String> {
        self.entry.file_name().to_str().map(String::from)
    }
}

impl Display for DirNode {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let keywords = [
            self.r#type.name(),
            self.r#type.path(),
            "Created At",
            "Modified At",
        ];
        let mut filename = self.file_name().unwrap_or_default();
        filename.truncate(MAX_PATH_LEN);
        let values = [
            filename,
            self.path().display().to_string(),
            self.created.format(DATE_FMT).to_string(),
            self.modified.format(DATE_FMT).to_string(),
        ];
        let (path, sep) = fold(&self.path());
        let lines = path.lines().collect::<Vec<_>>();
        let mut lines_iter = lines.into_iter();
        let first_line = lines_iter.next().unwrap();
        let last_line = lines_iter.next_back().unwrap_or_default();
        let mut last_line_parts = Vec::new();
        let mut acc = String::new();
        for each_char in last_line.chars() {
            if acc.len() < MAX_PATH_LEN {
                acc.push(each_char);
            } else {
                last_line_parts.push(acc.to_string());
                acc.clear();
            }
        }
        last_line_parts.push(acc);
        let mut lines = lines_iter.map(String::from).collect::<Vec<_>>();
        lines.extend(last_line_parts);
        let lines = lines
            .into_iter()
            .map(|l| format!("{:<MAX_KEY_WIDTH$}  {l}", ""))
            .collect::<Vec<_>>()
            .join("\n");
        let lines = if lines.is_empty() {
            first_line.to_string()
        } else {
            format!("{first_line}\n{lines}")
        };
        let lines = lines.trim_end_matches(sep);
        let lines = lines.trim_end_matches("\n");
        write!(
            f,
            r#"{:<MAX_KEY_WIDTH$}: {:<MAX_PATH_LEN$}
{:<MAX_KEY_WIDTH$}: {:<MAX_PATH_LEN$}
{:<MAX_KEY_WIDTH$}: {:<MAX_PATH_LEN$}
{:<MAX_KEY_WIDTH$}: {:<MAX_PATH_LEN$}
"#,
            keywords.first().unwrap(),
            values.first().unwrap(),
            keywords.get(1).unwrap(),
            lines,
            keywords.get(2).unwrap(),
            values.get(2).unwrap(),
            keywords.last().unwrap(),
            values.last().unwrap(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::home::get_home;
    use std::fs;

    #[test]
    fn test_dir_node() {
        let home = get_home();
        let mut entries = fs::read_dir(&home)
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        let dir_nodes = entries
            .drain(0..3)
            .map(DirNode::build)
            .collect::<FinderResult<Vec<DirNode>>>()
            .unwrap();
        for node in dir_nodes {
            println!("node = \n{node}")
        }
    }

    #[test]
    fn test_fold() {
        let home = get_home();
        let mut entries = fs::read_dir(&home)
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        let nodes = entries
            .drain(0..3)
            .map(DirNode::build)
            .collect::<FinderResult<Vec<DirNode>>>()
            .unwrap();
        let first_node = nodes.last().unwrap();
        let path = first_node.path();
        let entries = fs::read_dir(&path)
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap()
            .drain(0..1)
            .map(DirNode::build)
            .collect::<FinderResult<Vec<DirNode>>>()
            .unwrap();
        let entry = entries.last().unwrap();
        let path = entry.path();
        println!("path = {}", path.display());
        let (actual, size) = fold(&path);
        println!("size = {size}");
        println!("{actual}");
        println!("{entry}")
    }
}
