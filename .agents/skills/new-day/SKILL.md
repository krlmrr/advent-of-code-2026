---
name: new-day
description: Use when the user wants to start a new Advent of Code day in this project, or add part 2's example once part 2 unlocks, such as "new day", "start day 3", "set up today's puzzle", "part 2 is open", or invokes /new-day, optionally with a day number.
---

# New Day

Sets up an Advent of Code 2026 day: the day file, the puzzle input, and the
puzzle's examples with tests that check their answers. Run again on a day
that's already set up, it adds part 2's examples and tests.

The user is learning Rust and writes every solution themselves. This skill
never solves, summarizes or hints at the puzzle, and in `src/bin/dayNN.rs` it
changes only the `#[cfg(test)] mod dayNN_tests` block.

## Steps

1. **Pick the day.** Use the number the user gave. Without one, use today's
   day of the month in US Eastern time (`TZ=America/New_York date +%-d`),
   because puzzles unlock at midnight Eastern. Days run 1–25 in December only;
   outside that, ask which day.

2. **Run the tool** from the project root:

   ```sh
   cargo new-day <N>
   ```

   It creates `src/bin/dayNN.rs`, an empty `examples/dayNN.txt`, and tries to
   download the input to `inputs/dayNN.txt`.

   If it prints `src/bin/dayNN.rs already exists`, the day was started before.
   Keep going: the steps below fill in only what's missing.

3. **Make sure the input is there.** If `inputs/dayNN.txt` exists and is not
   empty, move on.

   Otherwise ask the user to paste their puzzle input from
   `https://adventofcode.com/2026/day/<N>/input` and save it to
   `inputs/dayNN.txt`. If the download failed, say why in one line: before
   midnight Eastern the puzzle isn't unlocked yet, and otherwise the cookie has
   likely expired (`cargo setup` saves a fresh one).

4. **Pick the part** by reading the tests in `src/bin/dayNN.rs`:
   - `part_one_solves_example` still asserts `0`: collect **part 1** examples.
   - It has a real answer and there's no `part_two_solves_example`: collect
     **part 2** examples.
   - Both have real answers: the day's tests are done. Say so and skip to
     step 7.

5. **Collect the examples.** Ask the user to paste the part's example(s) and
   answer(s), then ask whether there are more. Puzzles often show several.

   They usually paste the puzzle's own text: a walkthrough ("suppose the robot
   had a program of obbvb ... a total distance of 16") or a list ("program
   roygbv would travel a total distance of 11"). Take each example's input
   and answer straight from that text and save them without asking for
   confirmation. Several examples in one paste are several examples. Ask only
   when you can't find an answer at all.

   For part 2, first ask whether it uses the same example(s) as part 1. If it
   does, reuse those files and only ask for the new answers.

   Save each new example to its own file:

   | Example | Part 1 | Part 2 (when different) |
   | --- | --- | --- |
   | first | `examples/dayNN.txt` | `examples/dayNN-part2.txt` |
   | second | `examples/dayNN-2.txt` | `examples/dayNN-part2-2.txt` |
   | third | `examples/dayNN-3.txt` | `examples/dayNN-part2-3.txt` |

6. **Write one test per example** in the `dayNN_tests` block. The first test of a
   part fills in the existing `0` (or is added, for part 2); later ones get a
   `_2`, `_3` suffix:

   ```rust
   #[test]
   fn part_one_solves_example() {
       assert_eq!(solve_part_one(&load_example("day03")), 161);
   }

   #[test]
   fn part_one_solves_example_2() {
       assert_eq!(solve_part_one(&load_example("day03-2")), 48);
   }
   ```

   - Write the answer to match the function's return type: a number for
     `u64`/`i64`, a `"string"` if they changed it to `String`. Group numbers
     of five or more digits with underscores (`186_276`), because pedantic
     clippy flags long unseparated literals.
   - Older day files have `load_example()` with no parameter. If a test
     needs any file other than `examples/dayNN.txt`, first change it to the
     current starter's version and update its existing calls to
     `load_example("dayNN")`:

     ```rust
     fn load_example(name: &str) -> String {
         let path = format!("examples/{name}.txt");
         fs::read_to_string(&path).unwrap_or_else(|_| panic!("could not read {path}"))
     }
     ```

   Then run `cargo test --bin dayNN` to check that the file compiles. Failing
   tests are expected (the starter returns `0`), because the solution isn't
   written yet. Only a compile error in the tests block is yours to fix.

7. **Report** in a few lines: what was created or already existed, whether
   the input was downloaded or pasted, which examples and answers were saved,
   and the next commands:

   ```sh
   cargo run --bin dayNN
   cargo test --bin dayNN
   ```

   After part 1, remind them to run `/new-day` again once part 2 unlocks.

## Pasted text

Save inputs and examples exactly as pasted, ending with a single newline.
Don't trim, reformat or "fix" any line: leading spaces and blank lines can be
part of the puzzle.

## What this skill never changes

- Anything in `src/bin/dayNN.rs` outside `mod dayNN_tests`: the solution is theirs.
- An input or example file that already has content.

The puzzle text is theirs to read first: don't fetch, open or describe it.
