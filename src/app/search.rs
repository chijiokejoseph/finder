use crate::app::config::Config;
use crate::app::display::{print_error, print_success, print_timer};
use crate::app::structs::{DirNode, Entries};
use crate::{FinderError, FinderResult, Nodes};
use regex::Regex;
use std::fs;
use std::fs::DirEntry;
use std::time::Instant;

fn get_filename(dir: &DirEntry) -> String {
    dir.file_name()
        .to_str()
        .map(String::from)
        .unwrap_or_default()
}

fn is_private(entry: &DirEntry) -> bool {
    let filename = get_filename(entry);
    filename.as_str() == "AppData" || filename.as_str() == "ProgramData"
}

fn search_dir(reg: &Regex, dir: DirEntry) -> FinderResult<Entries> {
    if is_private(&dir) {
        return Ok(Vec::new());
    }

    if dir.path().is_file() {
        let filename = get_filename(&dir);
        return if reg.is_match(&filename) {
            Ok(vec![dir])
        } else {
            Ok(Vec::new())
        };
    }
    let entries = fs::read_dir(dir.path())
        .map_err(|_| FinderError::SystemError)?
        .filter_map(Result::ok)
        .collect::<Entries>();

    search_entries(reg, entries)
}

fn search_entries(reg: &Regex, entries: Entries) -> FinderResult<Entries> {
    if entries.is_empty() {
        return Ok(Vec::new());
    }

    let filtered = entries
        .into_iter()
        .map(|entry| search_dir(reg, entry))
        .filter_map(Result::ok)
        .collect::<Vec<Entries>>()
        .into_iter()
        .flatten()
        .collect::<Entries>();
    Ok(filtered)
}

pub fn search(query: &str, config: &Config) -> FinderResult<Nodes> {
    let start = Instant::now();
    print_timer(
        "Searches take approximately 5 ~ 10mins.\nHere's some *Kaffee oder Tee* while you wait ☕...",
    );
    let original = query;
    let root = config.get_root();
    let case_sensitive = config.get_case_sensitive();
    let query = if query.contains("*.") && !query.contains(".*") {
        query.replace("*.", ".*")
    } else {
        query.to_string()
    };
    let parts = query.lines().collect::<Vec<_>>();
    let parts = parts
        .iter()
        .copied()
        .map(|value| format!("({value})"))
        .collect::<Vec<_>>();
    let query = parts.join("|");
    let query = if !case_sensitive {
        format!("(?i){query}")
    } else {
        query
    };
    let reg = match Regex::new(&query) {
        Ok(reg) => reg,
        Err(_) => {
            let msg = format!("Invalid query received. Query = '{original}', Resolved = '{query}'");
            print_error(&format!("\n{msg}\n"));
            return Err(FinderError::QueryError);
        }
    };
    let entries = fs::read_dir(root)
        .map_err(|_| FinderError::SystemError)?
        .collect::<Result<Entries, _>>()
        .map_err(|_| FinderError::SystemError)?;
    let filenames = search_entries(&reg, entries)?;
    let count = filenames.len();
    let stop = Instant::now();
    let duration = stop - start;
    let total_secs = duration.as_secs();
    let mins = total_secs / 60;
    let secs = total_secs % 60;
    print_success(&format!(
        "Search completed with {count} paths found under {mins} mins {secs} secs"
    ));
    filenames
        .into_iter()
        .map(DirNode::build)
        .collect::<FinderResult<Vec<DirNode>>>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_search() {
        println!(
            "Searches take approximately 5 ~ 10mins.\nHere's some coffee while you wait ☕..."
        );
        let nodes = search("Documents", &Config::new()).unwrap();
        for node in nodes {
            println!("{node}\n")
        }
    }
}
