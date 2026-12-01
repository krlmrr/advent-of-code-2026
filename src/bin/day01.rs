use std::fs;

fn main() {
    let puzzle_input = load_puzzle_input();

    println!("Part 1: {}", solve_part_one(&puzzle_input));
    println!("Part 2: {}", solve_part_two(&puzzle_input));
}

fn load_puzzle_input() -> String {
    fs::read_to_string("inputs/day01.txt").expect("could not read inputs/day01.txt")
}

fn solve_part_one(puzzle_input: &str) -> u64 {
    todo!("solve part one using puzzle_input")
}

fn solve_part_two(puzzle_input: &str) -> u64 {
    todo!("solve part two using puzzle_input")
}
