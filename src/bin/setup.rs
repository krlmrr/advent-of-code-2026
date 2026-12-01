use std::fs;
use std::io::{self, Write};

use advent_of_code_2026::session_path;

fn main() {
    let path = session_path();

    if path.exists() {
        println!(
            "{} already exists; pasting a new cookie replaces it.",
            path.display()
        );
    }

    print!("Paste your adventofcode.com session cookie (or press Enter to skip): ");
    io::stdout().flush().expect("could not write to terminal");

    let mut session = String::new();
    io::stdin()
        .read_line(&mut session)
        .expect("could not read from terminal");

    let session = session.trim();

    if session.is_empty() && path.exists() {
        println!("Kept the existing cookie.");
        return;
    }

    fs::write(&path, format!("{session}\n")).expect("could not write session file");

    if session.is_empty() {
        println!(
            "Created an empty {}. Paste your cookie into it, or run `cargo setup` again.",
            path.display()
        );
        return;
    }

    println!("Saved your cookie to {} (ignored by git).", path.display());
}
