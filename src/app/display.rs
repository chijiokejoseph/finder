use std::io;
use std::io::Write;

pub fn request(prompt: &str) {
    let prompt = prompt.lines().collect::<Vec<_>>().join("\n🔊 ");
    let prompt = prompt.trim_start();
    print!("\n\n🔊️{prompt}");
    io::stdout().flush().unwrap();
}

#[derive(Debug, Clone, Copy, Default)]
pub enum MenuFlag {
    Main,
    Custom(&'static str),
    #[default]
    None,
}

pub fn print_menu(menu: &[&str], flag: MenuFlag) {
    match flag {
        MenuFlag::Main => println!("\n\n{}📅 MAIN MENU 📅{}", "=".repeat(20), "=".repeat(20)),
        MenuFlag::Custom(name) => println!(
            "\n{}📜 {val:^size$} 📜{}",
            "=".repeat(20),
            "=".repeat(20),
            val = name.to_uppercase(),
            size = if name.len() % 2 == 0 {
                name.len()
            } else {
                name.len() + 1
            }
        ),
        MenuFlag::None => println!("\n{}📜 SUB MENU 📜{}", "=".repeat(20), "=".repeat(20)),
    }
    println!("Select from the following Menu");
    for (idx, &item) in menu.iter().enumerate() {
        println!("{}. {item}", idx + 1);
    }
    match flag {
        MenuFlag::Main => println!(
            "{}📅 {val:^size$} 📅{}",
            "=".repeat(20),
            "=".repeat(20),
            val = "Menu",
            size = "MAIN MENU".len()
        ),
        MenuFlag::Custom(name) => println!(
            "{}📜 {val:^size$} 📜{}",
            "=".repeat(20),
            "=".repeat(20),
            val = "Menu",
            size = if name.len() % 2 == 0 {
                name.len()
            } else {
                name.len() + 1
            }
        ),
        MenuFlag::None => println!(
            "{}📜 {val:^size$} 📜{}",
            "=".repeat(20),
            "=".repeat(20),
            val = "Menu",
            size = "SUB MENU".len()
        ),
    }
}

fn wrap(msg: &str, emoji: &str) -> String {
    msg.lines()
        .collect::<Vec<_>>()
        .join(&format!(" {emoji}\n{emoji} "))
}

pub fn print_timer(msg: &str) {
    let msg = wrap(msg, "⌚");
    println!("\n⌚ {msg} ⌚\n")
}

pub fn print_success(msg: &str) {
    let msg = wrap(msg, "✅");
    println!("\n✅ {msg} ✅\n")
}

pub fn print_error(msg: &str) {
    let msg = wrap(msg, "❌");
    eprintln!("\n❌ {msg} ❌\n")
}

pub fn print_bye() {
    println!("\n👋 Bis später. Tschüss 👋")
}
