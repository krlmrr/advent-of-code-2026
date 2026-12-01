use std::fs;
use std::path::PathBuf;

use advent_of_code_2026::{download_input, input_path, parse_day};

const TEMPLATE: &str = r#"advent_of_code_2026::solution!(DAY);

pub fn part_one(_input: &str) -> Option<u64> {
    None
}

pub fn part_two(_input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "";

    #[test]
    fn part_one_solves_example() {
        assert_eq!(part_one(EXAMPLE), None);
    }

    #[test]
    fn part_two_solves_example() {
        assert_eq!(part_two(EXAMPLE), None);
    }
}
"#;

fn main() {
    let day = parse_day(std::env::args().nth(1));
    let solution_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src/bin")
        .join(format!("{day:02}.rs"));

    if solution_path.exists() {
        eprintln!("{} already exists", solution_path.display());
        std::process::exit(1);
    }

    fs::write(&solution_path, TEMPLATE.replace("DAY", &day.to_string()))
        .expect("could not write solution file");
    println!("Created {}", solution_path.display());

    match download_input(day) {
        Ok(()) => println!("Saved {}", input_path(day).display()),
        Err(message) => println!("{message}"),
    }
}
