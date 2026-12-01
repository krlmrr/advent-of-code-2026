use std::fs;

use tools::{day_path, download_input, input_path, parse_day};

const TEMPLATE: &str = r#"use std::fs;

fn main() {
    let puzzle_input = load_puzzle_input();

    println!("Part 1: {}", solve_part_one(&puzzle_input));
    println!("Part 2: {}", solve_part_two(&puzzle_input));
}

fn load_puzzle_input() -> String {
    fs::read_to_string("inputs/dayNN.txt").expect("could not read inputs/dayNN.txt")
}

fn solve_part_one(_puzzle_input: &str) -> u64 {
    todo!("solve part one using puzzle_input")
}

fn solve_part_two(_puzzle_input: &str) -> u64 {
    todo!("solve part two using puzzle_input")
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
