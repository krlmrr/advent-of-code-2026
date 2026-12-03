use std::fs;

use tools::{
    cargo_manifest_path, day_path, day_tests_path, download_input, example_path, input_path,
    parse_day,
};

const MAIN_TEMPLATE: &str = r#"use std::fs;

fn main() {
    let puzzle_input = load_puzzle_input();

    println!("Part 1: {}", solve_part_one(&puzzle_input));
    println!("Part 2: {}", solve_part_two(&puzzle_input));
}

fn load_puzzle_input() -> String {
    fs::read_to_string("puzzles/dayNN/input.txt").expect("could not read puzzles/dayNN/input.txt")
}

fn solve_part_one(_puzzle_input: &str) -> u64 {
    // Write your part one solution here, using puzzle_input.
    0
}

fn solve_part_two(_puzzle_input: &str) -> u64 {
    // Write your part two solution here, using puzzle_input.
    0
}

#[cfg(test)]
mod dayNN_tests;
"#;

const TESTS_TEMPLATE: &str = r#"use super::*;

fn load_example(name: &str) -> String {
    let path = format!("puzzles/dayNN/examples/{name}.txt");
    fs::read_to_string(&path).unwrap_or_else(|_| panic!("could not read {path}"))
}

#[test]
fn part_one_solves_example() {
    assert_eq!(solve_part_one(&load_example("example")), 0);
}
"#;

fn main() {
    let day = parse_day(std::env::args().nth(1));
    let path = day_path(day);

    if path.exists() {
        eprintln!("{} already exists", path.display());
        std::process::exit(1);
    }

    fs::create_dir_all(
        example_path(day)
            .parent()
            .expect("examples folder has a parent"),
    )
    .expect("could not create the day's folders");

    fs::write(&path, MAIN_TEMPLATE.replace("NN", &format!("{day:02}")))
        .expect("could not write day file");
    println!("Created {}", path.display());

    let tests_path = day_tests_path(day);
    fs::write(
        &tests_path,
        TESTS_TEMPLATE.replace("NN", &format!("{day:02}")),
    )
    .expect("could not write tests file");
    println!("Created {}", tests_path.display());

    add_bin_to_cargo_manifest(day);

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

fn add_bin_to_cargo_manifest(day: u8) {
    let manifest_path = cargo_manifest_path();
    let manifest = fs::read_to_string(&manifest_path).expect("could not read Cargo.toml");
    let bin_entry =
        format!("\n[[bin]]\nname = \"day{day:02}\"\npath = \"puzzles/day{day:02}/main.rs\"\n");

    if manifest.contains(&format!("name = \"day{day:02}\"")) {
        return;
    }

    fs::write(&manifest_path, manifest + &bin_entry).expect("could not update Cargo.toml");
    println!("Added day{day:02} to Cargo.toml");
}
