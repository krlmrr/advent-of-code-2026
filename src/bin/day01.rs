use std::cmp::Reverse;
use std::collections::HashMap;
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
    let mut counts = HashMap::new();

    for id in puzzle_input.lines() {
        let current_count = counts.get(id).copied().unwrap_or(0);

        counts.insert(id, current_count + 1);
    }

    let mut sorted: Vec<_> = counts.into_iter().collect();

    sorted.sort_by_key(|id| Reverse(id.1));

    sorted
        .iter()
        .take(3)
        .map(|pair| pair.0.parse::<u64>().unwrap())
        .product()
}

fn solve_part_two(puzzle_input: &str) -> u64 {
    let mut counts = HashMap::new();

    for id in puzzle_input.lines() {
        let current_count = counts.get(id).copied().unwrap_or(0);

        counts.insert(id, current_count + 1);
    }

    let mut sorted: Vec<_> = counts.into_iter().collect();

    sorted.sort_by_key(|id| id.1);

    sorted
        .iter()
        .take(3)
        .map(|pair| pair.0.parse::<u64>().unwrap())
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load_example() -> String {
        fs::read_to_string("examples/day01.txt").expect("could not read examples/day01.txt")
    }

    #[test]
    fn part_one_solves_example() {
        assert_eq!(solve_part_one(&load_example()), 186276);
    }
}
