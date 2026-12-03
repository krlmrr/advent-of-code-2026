# How This Project Works

## The Layout

```
advent-of-code-2026/
├── puzzles/
│   ├── day01/              ← everything for day 1
│   │   ├── main.rs         ← your code
│   │   ├── day01_tests.rs  ← your tests
│   │   ├── input.txt       ← your puzzle input (never committed)
│   │   ├── puzzle.md       ← the puzzle text, to reread offline (never committed)
│   │   └── examples/       ← the puzzle's examples, for tests (never committed)
│   │       └── example.txt
│   └── day02/              ← and so on
├── tools/                  ← helper commands (you never need to open this)
├── Cargo.toml              ← project settings, and the list of days
├── bacon.toml              ← tells bacon to watch puzzles/
└── .aoc-session            ← your login cookie, made by `cargo setup` (never committed)
```

That's it: **one folder per day, holding its code, input, puzzle text and
examples.** Only the two `.rs` files are committed.

## Running a Day

```sh
cargo run --bin day01
```

This compiles `puzzles/day01/main.rs` and runs it. Each day is a separate
program, listed as a `[[bin]]` in `Cargo.toml`, and `--bin day01` picks which
one to run. (Cargo only finds programs on its own in `src/bin/`, so days
outside it have to be listed. `cargo new-day` adds them for you.)

Run it from the project folder, because that's where it looks for
`puzzles/day01/input.txt`.

## A Day File, Top to Bottom

```rust
use std::fs;

fn main() {
    let puzzle_input = load_puzzle_input();

    println!("Part 1: {}", solve_part_one(&puzzle_input));
    println!("Part 2: {}", solve_part_two(&puzzle_input));
}

fn load_puzzle_input() -> String {
    fs::read_to_string("puzzles/day01/input.txt").expect("could not read puzzles/day01/input.txt")
}

fn solve_part_one(_puzzle_input: &str) -> u64 {
    // Write your part one solution here, using puzzle_input.
    0
}

fn solve_part_two(_puzzle_input: &str) -> u64 {
    // Write your part two solution here, using puzzle_input.
    0
}
```

Read it top to bottom:

1. **`main`** is where every Rust program starts. It loads your puzzle input,
   gives it to `solve_part_one` and `solve_part_two`, and prints their answers.
2. **`load_puzzle_input`** reads `puzzles/day01/input.txt` and returns the whole file
   as one `String`. If the file is missing, `.expect(...)` stops the program
   with that message. You don't need to change this function.
3. **`solve_part_one` and `solve_part_two` are where you write your solution.**
   Each one receives the puzzle input and returns the answer.

The comment and the `0` are a placeholder. The function promises to return a
`u64`, so it needs some number to compile, and `0` is the stand-in. Until you
write a part, it prints `0`, which is not your answer. Replace both lines with
your code.

**When you start writing a part, remove the underscore: `_puzzle_input` becomes
`puzzle_input`.** A leading `_` tells Rust "this is unused on purpose," which
keeps the compiler from warning about the empty starter. Once you use it, the
underscore no longer fits.

- `puzzle_input: &str` is the whole file as text. The `&` means the function
  borrows it (reads it without taking ownership), so both parts can use it.
- `-> u64` means it returns an unsigned 64-bit number. If an answer can be
  negative, change it to `i64`. If it's text, change it to `String`.
- The last line of a function, written without a semicolon, is what it returns.
  No `return` keyword needed.

You can add your own helper functions, `struct`s and `enum`s anywhere in the file.

## Two Parts Per Day

Each day's puzzle has two parts, and each part is worth a star.

- **Part 1** is shown first. Write `solve_part_one`, run it, and submit the
  answer on the website.
- **Part 2** appears only after you solve part 1. It uses **the same input** but
  changes the rules. Write `solve_part_two` then. Until you get there,
  a run prints `Part 2: 0`. That's the placeholder, not an answer.

Both parts usually need the input broken up the same way, so a `parse` function
that both call is common:

```rust
fn parse(puzzle_input: &str) -> Vec<u64> {
    puzzle_input.lines().map(|line| line.parse().unwrap()).collect()
}

fn solve_part_one(puzzle_input: &str) -> u64 {
    let numbers = parse(puzzle_input);
    ...
}
```

## Starting a New Day

```sh
cargo new-day 2
```

This creates `puzzles/day02/` with `main.rs` (the same starter as above), its
tests in `day02_tests.rs`, and an empty `examples/example.txt` for the puzzle's example, adds `day02` to
`Cargo.toml`, and downloads your input to `puzzles/day02/input.txt`. Then run
it:

```sh
cargo run --bin day02
```

If you don't want to use the tool, do it by hand instead:

1. Copy `puzzles/day01/main.rs` and `day01_tests.rs` into `puzzles/day02/`,
   rename the tests file `day02_tests.rs`, and change `day01` to `day02`
   everywhere in both.
2. Add it to the end of `Cargo.toml`:
   ```toml
   [[bin]]
   name = "day02"
   path = "puzzles/day02/main.rs"
   ```
3. Copy the input from `adventofcode.com/2026/day/2/input` into
   `puzzles/day02/input.txt`.
4. Paste the puzzle's example into a new file,
   `puzzles/day02/examples/example.txt`.

Puzzles unlock at midnight US Eastern time (11 PM Central). Before then,
downloads fail.

## One-Time Setup: Your Session Cookie

Downloading needs your **session cookie**, which is how adventofcode.com knows
it's you. Everyone gets a different input, so it can't download without it.

### 1. Copy It From Your Browser

**Chrome, Arc, Brave or Edge**

1. Go to adventofcode.com and make sure you're logged in.
2. Press **Cmd+Option+I** to open DevTools.
3. Click the **Application** tab. If you can't see it, click `»` for more tabs.
4. In the left sidebar, open **Cookies** and click `https://adventofcode.com`.
5. Double-click the **Value** of the row named **`session`** and copy it.

**Safari**

1. Turn on developer tools: **Safari → Settings → Advanced**, then check
   **"Show features for web developers"**.
2. Go to adventofcode.com while logged in and press **Cmd+Option+I**.
3. Open **Storage**, then **Cookies**, and copy the value of **`session`**.

**Firefox**

1. Go to adventofcode.com while logged in and press **Cmd+Option+I**.
2. Open **Storage**, then **Cookies** → `https://adventofcode.com`, and copy the
   value of **`session`**.

### 2. Save It

```sh
cargo setup
```

Paste the cookie when it asks and press Enter. It's saved to `.aoc-session` in
the project folder. Git ignores that file, so it's never pushed to GitHub.

### 3. Check It

```sh
cargo download 1
```

It should print `Saved .../puzzles/day01/input.txt`.

The cookie typically lasts about a month. If downloads start failing, copy a
fresh one and run `cargo setup` again. Treat it like a password: anyone with it
can use your Advent of Code account.

## All the Commands

| Command | What it does |
| --- | --- |
| `cargo run --bin day01` | runs day 1 |
| `cargo new-day 2` | creates day 2's folder and downloads its input |
| `cargo download 2` | downloads day 2's input only |
| `cargo setup` | saves your session cookie (one time) |
| `cargo clippy` | suggests more idiomatic Rust (also runs on commits with code) |
| `cargo fmt` | formats your code |

`new-day`, `download` and `setup` are shortcuts defined in
`.cargo/config.toml`. They run the programs in `tools/`. `run`, `clippy` and
`fmt` are built into Cargo.

## Rust Patterns You'll Use Constantly

Breaking the input apart:

```rust
input.lines()                  // one item per line
line.split_whitespace()        // words separated by any spaces
line.split(',')                // split on a character
line.split_once(" -> ")        // Some((left, right)) for exactly two pieces
line.chars()                   // one character at a time
input.split("\n\n")            // blocks separated by blank lines
```

Turning text into a number:

```rust
let number: u64 = text.parse().unwrap();
```

`.parse()` can fail, so it returns a `Result`. `.unwrap()` means "stop the
program if it failed", which is fine for puzzle input you trust.

Loops and iterators do the same job, so use whichever you can read:

```rust
let mut total = 0;
for line in input.lines() {
    total += line.len() as u64;
}
total
```

```rust
input.lines().map(|line| line.len() as u64).sum()
```

- Variables can't change unless you declare them with `let mut`.
- `|line| ...` is a closure: a small inline function.
- Iterator methods like `.map`, `.filter`, `.sum`, `.max` and `.count` are worth
  learning early. They replace most loops.

Collections you'll reach for:

| Type | Use it for |
| --- | --- |
| `Vec<T>` | a list |
| `HashMap<K, V>` | looking things up by key |
| `HashSet<T>` | "have I seen this before?" |
| `VecDeque<T>` | a queue |

The last three need importing at the top of the file:

```rust
use std::collections::{HashMap, HashSet, VecDeque};
```

## Testing Against the Example

Every puzzle includes a small example with its answer. Checking your code
against it is the fastest way to find a bug, because it's small enough to work
through by hand.

1. Paste the example from the puzzle into `puzzles/day02/examples/example.txt`,
   exactly as shown.
2. In `day02_tests.rs`, change the `0` in the test to the example's
   answer:
   ```rust
   #[test]
   fn part_one_solves_example() {
       assert_eq!(solve_part_one(&load_example("example")), 0);
   }
   ```
3. Run:
   ```sh
   cargo test --bin day02
   ```

- `load_example("example")` works like `load_puzzle_input`, but reads
  `puzzles/day02/examples/example.txt`.
- The tests live in their own file next to `main.rs`. The last lines of
  `main.rs` pull it in:
  ```rust
  #[cfg(test)]
  mod day02_tests;
  ```
  `mod day02_tests;` tells Rust to load `day02_tests.rs` as a module, and
  `#[cfg(test)]` means it only exists when you run `cargo test`.
- `use super::*` at the top of the tests file lets the tests see
  `solve_part_one` and `solve_part_two`, which live in `main.rs`, the
  module's parent.
- Tests hide `println!` and `dbg!` output unless you add `-- --nocapture`:
  `cargo test --bin day02 -- --nocapture`.
- For part 2, copy the test function, rename it `part_two_solves_example`, and
  call `solve_part_two` with the part 2 example answer.

Some puzzles give a different example for part 2. If yours does, save it as
`examples/example-part2.txt` and load it with `load_example("example-part2")`.

Some puzzles give several examples for one part. Save each in its own file
(`examples/example.txt`, `examples/example-2.txt`, ...) and give each its own test
(`part_one_solves_example`, `part_one_solves_example_2`, ...).

In Claude Code, `/new-day` asks you for the examples and their answers and
writes these tests for you. Once part 2 unlocks, `/part-two` does the same for
part 2. Neither needs a day number: `/new-day` starts the day after your last
one, and `/part-two` picks the day you're working on.

## When the Compiler Complains

Read the whole error, including the `help:` lines. They often contain the exact
fix. Fighting the borrow checker is normal at first and gets easier quickly.

## Clippy

Clippy is Rust's linter: it reads your code and suggests more idiomatic ways to
write it. It came with your Rust install, so there's nothing to add.

```sh
cargo clippy
```

This project turns on clippy's **pedantic** rules for your day files (see
`[lints.clippy]` in `Cargo.toml`). They're stricter than the defaults and catch
smaller style points, like writing `186276` as `186_276`. That's a lot of
free feedback while you learn. Every warning includes a link explaining the
rule.

## Saving Your Work

```sh
git add puzzles/day01/ Cargo.toml
git commit -m "Day 1"
git push
```

Every commit that includes Rust code runs clippy first. If it finds any
warning, the commit is blocked until you fix it. Commits of only docs or
skills skip the check, so they go through while a day is still in
progress. In a real emergency, `git commit --no-verify` skips the check.

The check lives in `.githooks/pre-commit`. Git doesn't turn on a repo's hooks
by itself, so after cloning this project somewhere new, run this once:

```sh
git config core.hooksPath .githooks
```

## Learning Resources

- **The Rust Book** (doc.rust-lang.org/book): read chapters 1–8 over the month.
- **Rust by Example** (doc.rust-lang.org/rust-by-example): short runnable examples.
- **`rustup doc --std`**: the standard library docs, offline. The `str` and
  `Iterator` pages are the most useful for these puzzles.
