---
name: part-two
description: Use when the user has unlocked part 2 of an Advent of Code day in this project and wants it set up, such as "part 2 is open", "add part two", or invokes /part-two, optionally with a day number.
---

# Part Two

Adds part 2 to an Advent of Code 2026 day that `new-day` already started:
part 2's text in the local puzzle copy, and part 2's examples with tests that
check their answers.

The user is learning Rust and writes every solution themselves. This skill
never solves, summarizes or hints at the puzzle, and in
`puzzles/dayNN/main.rs` it changes only the `#[cfg(test)] mod dayNN_tests` block.

## Steps

1. **Pick the day.** Use the number the user gave. Otherwise use the day
   file changed in `git status --short puzzles/`, or failing that the highest
   existing `puzzles/dayNN/main.rs`.

2. **Check the day is ready** by reading the tests in `puzzles/dayNN/main.rs`:
   - No day file, or `part_one_solves_example` still asserts `0`: part 1
     isn't set up yet. Point them at `/new-day` and stop.
   - `part_two_solves_example` already exists: part 2 is set up. Say so and
     stop.

3. **Save the puzzle text.** Ask the user to paste part 2's text, from the
   `--- Part Two ---` heading down to the question at the end. Add it to the
   end of `puzzles/dayNN/puzzle.md`, after a blank line. If the file is missing,
   create it with just part 2. If the paste includes part 1 too, add only the
   part from `--- Part Two ---` on.

4. **Collect the examples** from that text. Take each example's input and
   answer straight from it and save them without asking for confirmation.
   Several examples in the text are several examples. Ask only when you
   can't find an answer at all.

   If the text gives no new example input, part 2 uses part 1's: reuse those
   files with part 2's answers. Otherwise save each new example to its own
   file in `puzzles/dayNN/examples/`: `example-part2.txt` for the first,
   then `example-part2-2.txt`, `example-part2-3.txt`, and so on.

5. **Write one test per example** at the end of the `dayNN_tests` block,
   named `part_two_solves_example`, then `_2`, `_3`:

   ```rust
   #[test]
   fn part_two_solves_example() {
       assert_eq!(solve_part_two(&load_example("example-part2")), 48);
   }
   ```

   Write the answer to match `solve_part_two`'s return type, and group
   numbers of five or more digits with underscores (`186_276`) for pedantic
   clippy.

   Older day files have `load_example()` with no parameter. Before adding a
   test that needs any file other than `examples/example.txt`, change it to
   the current starter's version and update its existing calls to
   `load_example("example")`:

   ```rust
   fn load_example(name: &str) -> String {
       let path = format!("puzzles/dayNN/examples/{name}.txt");
       fs::read_to_string(&path).unwrap_or_else(|_| panic!("could not read {path}"))
   }
   ```

   Then run `cargo test --bin dayNN`. Part 2's tests failing is expected
   (the starter returns `0`). Only a compile error in the tests block is
   yours to fix.

6. **Report** in a few lines: that part 2's text was saved, which examples
   and answers were saved, how many part 1 tests pass, and the next commands:

   ```sh
   cargo test --bin dayNN
   cargo run --bin dayNN
   ```

## Pasted text

Save examples and puzzle text exactly as pasted, ending with a single
newline. Leave out the website's controls (`To begin, get your puzzle
input.`, `Answer:`, `You can also [Share] this puzzle.`), but keep `Your
puzzle answer was ...`.

## What this skill never changes

- Anything in `puzzles/dayNN/main.rs` outside `mod dayNN_tests`: the
  solution is theirs.
- Part 1's tests and examples, beyond the `load_example` update above.
- A part already saved in `puzzles/dayNN/puzzle.md`.

The puzzle is theirs to work out: read the text they paste only to save it
and find the examples. Don't fetch it from the website, and don't summarize
or explain it.
