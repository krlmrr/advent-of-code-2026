use std::fs;

fn main() {
    let input = fs::read_to_string("inputs/day01.txt").expect("could not read inputs/day01.txt");

    println!("Part 1: {}", part_one(&input));
    println!("Part 2: {}", part_two(&input));
}

fn part_one(input: &str) -> u64 {
    input.lines().count() as u64
}

fn part_two(input: &str) -> u64 {
    input.lines().count() as u64
}
