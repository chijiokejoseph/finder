use crate::FinderError;
use crate::app::config::Config;
use crate::app::display::{MenuFlag, print_success};
use crate::app::inputs::{input_menu, input_num, input_str, input_true};
use std::path::Path;

pub fn config_routine(cfg: &mut Config) {
    loop {
        let menu = [
            "Configure Root folder",
            "Configure Search Display Size",
            "Toggle Case-Insensitive",
            "Exit",
        ];
        let (idx, _) = loop {
            break match input_menu(&menu, "Select an option: ", MenuFlag::Custom("Settings ⚙️"))
            {
                Ok(val) => val,
                Err(FinderError::SystemError) => panic!("System Error"),
                Err(FinderError::InvalidNum) => continue,
                Err(FinderError::Quit) => return,
                Err(FinderError::InvalidMenuOption) => continue,
                _ => unreachable!(),
            };
        };
        match idx {
            0 => {
                let root = match input_str("Enter new root folder: ") {
                    Ok(val) => val,
                    Err(_) => continue,
                };
                let root = Path::new(root.as_str());
                if cfg.set_root(root).is_err() {
                    continue;
                };
                print_success(&format!(
                    "Successfully set Search Root folder to '{}'",
                    root.display()
                ));
            }
            1 => {
                let display_num = loop {
                    let display_num = match input_num("Enter a number between 3 - 20: ") {
                        Ok(val) => val,
                        Err(_) => continue,
                    };

                    if !(3..=20).contains(&display_num) {
                        eprintln!("Expected a display number within the range 3 - 20");
                        continue;
                    }
                    break display_num;
                };
                cfg.set_display(display_num);
                print_success(&format!("Search Display Size set to {display_num}"));
            }
            2 => {
                let case_sensitive = loop {
                    let choice = match input_true("Select an option: ") {
                        Ok(val) => val,
                        Err(FinderError::SystemError) => panic!("System Error"),
                        Err(FinderError::InvalidNum) => continue,
                        Err(FinderError::Quit) => return,
                        Err(FinderError::InvalidMenuOption) => continue,
                        _ => unreachable!(),
                    };
                    break choice;
                };
                cfg.set_case(case_sensitive)
            }
            _ => break,
        }
    }
}
