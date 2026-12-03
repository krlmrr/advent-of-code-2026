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
