use std::fs;

use tools::{day_path, download_input, input_path, parse_day};

const TEMPLATE: &str = r#"use std::fs;

fn main() {
    let input = fs::read_to_string("inputs/dayNN.txt").expect("could not read inputs/dayNN.txt");

    println!("Part 1: {}", part_one(&input));
    println!("Part 2: {}", part_two(&input));
}

fn part_one(input: &str) -> u64 {
    input.lines().count() as u64
}

fn part_two(input: &str) -> u64 {
    input.lines().count() as u64
}
"#;

fn main() {
    let day = parse_day(std::env::args().nth(1));
    let path = day_path(day);

    if path.exists() {
        eprintln!("{} already exists", path.display());
        std::process::exit(1);
    }

    fs::write(&path, TEMPLATE.replace("NN", &format!("{day:02}")))
        .expect("could not write day file");
    println!("Created {}", path.display());

    match download_input(day) {
        Ok(()) => println!("Saved {}", input_path(day).display()),
        Err(message) => println!("{message}"),
    }

    println!("Run it with: cargo run --bin day{day:02}");
}
