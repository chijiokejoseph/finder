use crate::FinderError;
use crate::app::config::Config;
use crate::app::display::MenuFlag;
use crate::app::inputs::{input_menu, input_str};
use crate::app::search::search;
use crate::app::show::showcase;
use crate::app::structs::NodesRef;

pub fn search_routine(cfg: &Config) {
    loop {
        let query = match input_str("Enter a file/folder query to search for: ") {
            Ok(q) => q,
            Err(FinderError::SystemError) => continue,
            Err(FinderError::Quit) => return,
            Err(_) => panic!("Received unexpected error."),
        };
        let findings = match search(&query, cfg) {
            Ok(findings) => findings,
            Err(FinderError::SystemError) => continue,
            Err(FinderError::QueryError) => continue,
            Err(_) => panic!("Received unexpected error"),
        };
        let menu = ["View Results", "Search Again", "Exit"];
        let (idx, _) = loop {
            break match input_menu(&menu, "Select an option: ", MenuFlag::Custom("Search 🔍")) {
                Ok(val) => val,
                Err(FinderError::SystemError) => continue,
                Err(FinderError::Quit) => return,
                Err(FinderError::InvalidNum) => continue,
                _ => unreachable!(),
            };
        };

        match idx {
            0 => {
                view_sub_routine(&findings, cfg);
                break;
            }
            1 => continue,
            _ => break,
        }
    }
}

pub fn view_sub_routine(findings: NodesRef, cfg: &Config) {
    let mut start = 0;
    let count = findings.len();
    let shift = cfg.get_display_size();
    loop {
        showcase(findings, cfg, start);
        let menu: &[&str] = if start == 0 && count > shift {
            &["View Next Page", "Exit"]
        } else if start + shift > findings.len() && count > shift {
            &["View Previous Page", "Exit"]
        } else if count > shift {
            &["View Previous Page", "View Next Page", "Exit"]
        } else {
            &["Exit"]
        };
        let (_, val) = loop {
            break match input_menu(menu, "Select an option: ", MenuFlag::Custom("View Menu 📜")) {
                Ok(val) => val,
                Err(FinderError::SystemError) => panic!("System Error"),
                Err(FinderError::InvalidNum) => continue,
                Err(FinderError::Quit) => return,
                Err(FinderError::InvalidMenuOption) => continue,
                _ => unreachable!(),
            };
        };
        match val {
            "Exit" => break,
            "View Next Page" => {
                start += shift;
                continue;
            }
            "View Previous Page" => {
                start -= shift;
                continue;
            }
            _ => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_view() {
        let config = Config::default();
        let nodes = search("OneDrive", &config).unwrap();
        view_sub_routine(&nodes, &config);
    }
}
