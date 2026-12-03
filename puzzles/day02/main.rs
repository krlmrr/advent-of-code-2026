use std::cmp::Ordering;
use std::fs;

fn main() {
    let puzzle_input = load_puzzle_input();

    println!("Part 1: {}", solve_part_one(&puzzle_input));
    println!("Part 2: {}", solve_part_two(&puzzle_input));
}

fn load_puzzle_input() -> String {
    fs::read_to_string("puzzles/day02/input.txt").expect("could not read puzzles/day02/input.txt")
}

fn color_map(step: char) -> u64 {
    match step {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unknown step: {step}"),
    }
}

fn solve_part_one(puzzle_input: &str) -> u64 {
    let mut total_steps: u64 = 0;
    let mut current_location: u64 = 0;

    for instruction in puzzle_input.trim().chars() {
        let next_color = color_map(instruction);

        match next_color.cmp(&current_location) {
            Ordering::Equal => total_steps += 6,
            Ordering::Greater => total_steps += next_color - current_location,
            Ordering::Less => total_steps += 6 - current_location + next_color,
        }

        current_location = color_map(instruction);
    }

    total_steps
}

fn solve_part_two(puzzle_input: &str) -> u64 {
    let mut remaining_by_color = [0u64; 6];
    for instruction in puzzle_input.trim().chars() {
        let color = usize::try_from(color_map(instruction)).expect("color fits in usize");
        remaining_by_color[color] += 1;
    }

    let mut total_steps: u64 = 0;
    let mut current_location: usize = 0;

    for _ in 0..puzzle_input.trim().chars().count() {
        for distance_farthest_first in (1..=6).rev() {
            let next_color = (current_location + distance_farthest_first) % 6;
            if remaining_by_color[next_color] > 0 {
                remaining_by_color[next_color] -= 1;
                total_steps += distance_farthest_first as u64;
                current_location = next_color;
                break;
            }
        }
    }

    total_steps
}

#[cfg(test)]
mod day02_tests {
    use super::*;

    fn load_example(name: &str) -> String {
        let path = format!("puzzles/day02/examples/{name}.txt");
        fs::read_to_string(&path).unwrap_or_else(|_| panic!("could not read {path}"))
    }

    #[test]
    fn part_one_solves_example() {
        assert_eq!(solve_part_one(&load_example("example")), 16);
    }

    #[test]
    fn part_one_solves_example_2() {
        assert_eq!(solve_part_one(&load_example("example-2")), 11);
    }

    #[test]
    fn part_one_solves_example_3() {
        assert_eq!(solve_part_one(&load_example("example-3")), 30);
    }

    #[test]
    fn part_one_solves_example_4() {
        assert_eq!(solve_part_one(&load_example("example-4")), 35);
    }

    #[test]
    fn part_two_solves_example() {
        assert_eq!(solve_part_two(&load_example("example-part2")), 32);
    }

    #[test]
    fn part_two_solves_example_2() {
        assert_eq!(solve_part_two(&load_example("example-part2-2")), 33);
    }

    #[test]
    fn part_two_solves_example_3() {
        assert_eq!(solve_part_two(&load_example("example-part2-3")), 55);
    }

    #[test]
    fn part_two_solves_example_4() {
        assert_eq!(solve_part_two(&load_example("example-part2-4")), 103);
    }
}
