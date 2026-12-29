use finder::{
    Config, FinderError, MenuFlag, config_routine, input_menu, print_bye, search_routine,
};

fn main() {
    let mut config = Config::new();
    let menu = ["Search Folder", "Edit Configuration Settings", "Exit"];
    loop {
        let (idx, _) = match input_menu(&menu, "Select an option: ", MenuFlag::Main) {
            Ok(val) => val,
            Err(FinderError::SystemError) => panic!("System Error"),
            Err(FinderError::Quit) => return,
            _ => continue,
        };

        match idx {
            0 => search_routine(&config),
            1 => config_routine(&mut config),
            _ => break,
        }
    }
    print_bye();
}
