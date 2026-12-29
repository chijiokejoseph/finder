use crate::app::display::{MenuFlag, print_error, print_menu, request};
use crate::{FinderError, FinderResult};
use std::io;

pub const PROMPT_KEYWORDS: [&str; 3] = ["ENTER", "SELECT", "CHOOSE"];
pub const QUIT_MSG: &str = "Enter 'quit'/'q' to exit the current operation.";
pub const QUIT_WORDS: [&str; 2] = ["quit", "q"];

pub trait ToTitlecase {
    fn to_titlecase(&self) -> String;
}

pub fn to_title(string: &str) -> String {
    string
        .lines()
        .map(|line| {
            let mut chars = line.chars().collect::<Vec<_>>();
            let first = chars.drain(0..1).collect::<String>().to_uppercase();
            let rest = chars.into_iter().collect::<String>();
            format!("{first}{rest}")
        })
        .collect::<String>()
}

impl ToTitlecase for &str {
    fn to_titlecase(&self) -> String {
        to_title(self)
    }
}

impl ToTitlecase for String {
    fn to_titlecase(&self) -> String {
        to_title(self)
    }
}

fn add_quit_msg(prompt: &str) -> String {
    let prompt_lower = prompt.to_lowercase();
    let quit_idx = PROMPT_KEYWORDS
        .into_iter()
        .map(|q| prompt_lower.rfind(&q.to_lowercase()))
        .find(|opt| opt.as_ref().is_some())
        .flatten();
    if quit_idx.is_none() {
        return prompt.to_string();
    }
    let quit_idx = quit_idx.unwrap();
    let (pre, post) = prompt.split_at(quit_idx);
    let val = format!("{pre}\n{QUIT_MSG}\n{post}");
    let val = val.trim_start();
    let val = val.trim_start();
    val.trim_start_matches("\n").to_string()
}

pub fn input_str(prompt: &str) -> FinderResult<String> {
    let quit_prompt = add_quit_msg(prompt);
    request(&quit_prompt);
    let mut input = String::new();
    match io::stdin().read_line(&mut input) {
        Ok(_) => (),
        Err(_) => return Err(FinderError::SystemError),
    };
    let input = input.trim();
    let input_lower = input.to_lowercase();
    if QUIT_WORDS.contains(&input_lower.as_str()) {
        let err = FinderError::Quit;
        print_error(&format!("{err:?}"));
        return Err(FinderError::Quit);
    }
    Ok(input.to_string())
}

pub fn input_num(prompt: &str) -> FinderResult<usize> {
    let response = input_str(prompt)?;
    let num = match response.parse::<usize>() {
        Ok(n) => n,
        Err(_) => {
            print_error("The response from the user is not a number.");
            return Err(FinderError::InvalidNum);
        }
    };
    Ok(num)
}

pub type Choice<'a> = (usize, &'a str);
pub fn input_menu<'a>(menu: &[&'a str], prompt: &str, flag: MenuFlag) -> FinderResult<Choice<'a>> {
    let menu_len = menu.len();
    print_menu(menu, flag);
    let num = input_num(prompt)?;
    if num < 1 || num > menu_len {
        let msg = format!(
            "Response from user does not correspond to any option. Expected values between 1 - {menu_len}"
        );
        print_error(&msg);
        return Err(FinderError::InvalidMenuOption);
    }
    let idx = num - 1;
    let option = menu.get(idx).copied().unwrap();
    Ok((idx, option))
}

pub fn input_true(prompt: &str) -> FinderResult<bool> {
    let menu = ["Yes", "No"];
    let choice = input_menu(&menu, prompt, MenuFlag::default())?;
    Ok(choice.0 == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_quit_msg() {
        let msg = "Enter a file or folder to search for: ";
        let expected = format!("{QUIT_MSG}\n{msg}");
        let actual = add_quit_msg(msg);
        assert_eq!(actual, expected);
    }
}
