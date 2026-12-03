---
name: new-day
description: Use when the user wants to start a new Advent of Code day in this project, such as "new day", "start day 3", "set up today's puzzle", or invokes /new-day, optionally with a day number. For adding part 2 to a day already started, use part-two instead.
---

# New Day

Starts an Advent of Code 2026 day: the day file, the puzzle input, a local
copy of part 1's text, and part 1's examples with tests that check their
answers. Part 2 comes later, through the `part-two` skill.

The user is learning Rust and writes every solution themselves. This skill
never solves, summarizes or hints at the puzzle. Of the day's code it
changes only the tests file, `puzzles/dayNN/dayNN_tests.rs`, never
`puzzles/dayNN/main.rs`.

## Steps

1. **Pick the day.** Use the number the user gave. Without one, take the
   highest existing `puzzles/dayNN/main.rs` and add 1, or day 1 if there are
   none. Days run 1–25; past 25, say the event is over and stop.

2. **Run the tool** from the project root:

   ```sh
   cargo new-day <N>
   ```

   It creates the day's folder, `puzzles/dayNN/`, with `main.rs`, the tests
   file `dayNN_tests.rs` and an empty `examples/example.txt`, adds the day as a `[[bin]]` in `Cargo.toml`, and
   tries to download the input to `puzzles/dayNN/input.txt`.

   If it prints `puzzles/dayNN/main.rs already exists`, the day was started
   before.
   If `part_one_solves_example` already has a real answer (not `0`), part 1
   is set up: say so, point them at `/part-two` for part 2, and stop.
   Otherwise keep going: the steps below fill in only what's missing.

3. **Make sure the input is there.** If `puzzles/dayNN/input.txt` exists
   and is not empty, move on.

   Otherwise ask the user to paste their puzzle input from
   `https://adventofcode.com/2026/day/<N>/input` and save it to
   `puzzles/dayNN/input.txt`. If the download failed, say why in one line: before
   midnight Eastern the puzzle isn't unlocked yet, and otherwise the cookie has
   likely expired (`cargo setup` saves a fresh one).

4. **Save the puzzle text.** Ask the user to paste part 1's text, from the
   `--- Day N: ... ---` heading down to the question at the end, and save it
   to `puzzles/dayNN/puzzle.md`. It's gitignored, like `input.txt` and
   `examples/`, because Advent of Code asks that puzzle text not be
   republished.

5. **Collect the examples** from that text. Puzzles show them as a
   walkthrough ("suppose the robot had a program of obbvb ... a total
   distance of 16") or a list ("program roygbv would travel a total distance
   of 11"). Take each example's input and answer straight from the text and
   save them without asking for confirmation. Several examples in the text
   are several examples. Ask only when you can't find an answer at all.

   Save each example to its own file in `puzzles/dayNN/examples/`:
   `example.txt` for the first, then `example-2.txt`, `example-3.txt`, and
   so on.

6. **Write one test per example** in `puzzles/dayNN/dayNN_tests.rs`. The first fills
   in the existing `0`; later ones get a `_2`, `_3` suffix:

   ```rust
   #[test]
   fn part_one_solves_example() {
       assert_eq!(solve_part_one(&load_example("example")), 161);
   }

   #[test]
   fn part_one_solves_example_2() {
       assert_eq!(solve_part_one(&load_example("example-2")), 48);
   }
   ```

   Write the answer to match the function's return type: a number for
   `u64`/`i64`, a `"string"` if they changed it to `String`. Group numbers of
   five or more digits with underscores (`186_276`), because pedantic clippy
   flags long unseparated literals.

   Then run `cargo test --bin dayNN` to check that the file compiles. Failing
   tests are expected (the starter returns `0`), because the solution isn't
   written yet. Only a compile error in the tests file is yours to fix.

7. **Report** in a few lines: what was created or already existed, whether
   the input was downloaded or pasted, that the puzzle text was saved, which
   examples and answers were saved, and the next commands:

   ```sh
   cargo run --bin dayNN
   cargo test --bin dayNN
   ```

   Remind them to run `/part-two` once they solve part 1 and part 2 unlocks.

## Pasted text

Save inputs, examples and puzzle text exactly as pasted, ending with a single
newline. Don't trim, reformat or "fix" any line: leading spaces and blank
lines can be part of the puzzle.

The one exception is the website's controls copied below a puzzle: lines
like `To begin, get your puzzle input.`, `Answer:` and `You can also [Share]
this puzzle.` Leave those out of `puzzles/dayNN/puzzle.md`. Keep `Your puzzle answer
was ...`: that's their own record.

## What this skill never changes

- `puzzles/dayNN/main.rs`: the solution is theirs.
- An input or example file that already has content.
- A puzzle file that already has content.

The puzzle is theirs to work out: read the text they paste only to save it
and find the examples. Don't fetch it from the website, and don't summarize
or explain it.
