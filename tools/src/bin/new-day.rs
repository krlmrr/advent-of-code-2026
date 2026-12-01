use std::fs;

use tools::{day_path, download_input, example_path, input_path, parse_day};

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

#[cfg(test)]
mod tests {
    use super::*;

    fn load_example() -> String {
        fs::read_to_string("examples/dayNN.txt").expect("could not read examples/dayNN.txt")
    }

    #[test]
    fn part_one_solves_example() {
        assert_eq!(solve_part_one(&load_example()), 0);
    }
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

    let example = example_path(day);
    if !example.exists() {
        fs::write(&example, "").expect("could not write example file");
        println!(
            "Created {} (paste the puzzle's example here)",
            example.display()
        );
    }

    match download_input(day) {
        Ok(()) => println!("Saved {}", input_path(day).display()),
        Err(message) => println!("{message}"),
    }

    println!("Run it with: cargo run --bin day{day:02}");
}
