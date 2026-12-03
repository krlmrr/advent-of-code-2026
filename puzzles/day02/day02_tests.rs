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
