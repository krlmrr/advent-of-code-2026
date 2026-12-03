use std::collections::HashMap;
use std::fs;

fn main() {
    let puzzle_input = load_puzzle_input();

    println!("Part 1: {}", solve_part_one(&puzzle_input));
    println!("Part 2: {}", solve_part_two(&puzzle_input));
}

fn load_puzzle_input() -> String {
    fs::read_to_string("puzzles/day01/input.txt").expect("could not read puzzles/day01/input.txt")
}

fn count_ids(puzzle_input: &str) -> HashMap<&str, u64> {
    let mut counts = HashMap::new();

    for id in puzzle_input.lines() {
        let current_count = counts.get(id).copied().unwrap_or(0);

        counts.insert(id, current_count + 1);
    }

    counts
}

fn ids_sorted_by_count(puzzle_input: &str) -> Vec<u64> {
    let mut pairs: Vec<_> = count_ids(puzzle_input).into_iter().collect();

    pairs.sort_by_key(|pair| pair.1);

    pairs
        .into_iter()
        .map(|pair| pair.0.parse::<u64>().unwrap())
        .collect()
}

fn solve_part_one(puzzle_input: &str) -> u64 {
    ids_sorted_by_count(puzzle_input)
        .iter()
        .rev()
        .take(3)
        .product()
}

fn solve_part_two(puzzle_input: &str) -> u64 {
    ids_sorted_by_count(puzzle_input).iter().take(3).product()
}

#[cfg(test)]
mod day01_tests {
    use super::*;

    fn load_example() -> String {
        fs::read_to_string("puzzles/day01/examples/example.txt")
            .expect("could not read puzzles/day01/examples/example.txt")
    }

    #[test]
    fn part_one_solves_example() {
        assert_eq!(solve_part_one(&load_example()), 186_276);
    }

    #[test]
    fn part_two_solves_example() {
        assert_eq!(solve_part_two(&load_example()), 193_050);
    }
}
