# How This Project Works

## The Layout

```
advent-of-code-2026/
├── src/bin/
│   ├── day01.rs        ← your code for day 1
│   └── day02.rs        ← your code for day 2, and so on
├── inputs/
│   ├── day01.txt       ← your puzzle input for day 1 (never committed)
│   └── day02.txt
├── tools/              ← helper commands (you never need to open this)
├── Cargo.toml          ← project settings
└── .aoc-session        ← your login cookie, made by `cargo setup` (never committed)
```

That's it: **one file of code per day, one input file per day.**

## Running a Day

```sh
cargo run --bin day01
```

This compiles `src/bin/day01.rs` and runs it. That's standard Cargo: every file
in `src/bin/` is a separate program, and `--bin day01` picks which one to run.

Run it from the project folder, because that's where it looks for
`inputs/day01.txt`.

## A Day File, Top to Bottom

```rust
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
```

**`main`** is where every Rust program starts. Here it does three things:

1. `fs::read_to_string(...)` reads the whole input file into one `String`.
   `.expect(...)` stops the program with that message if the file is missing.
2. It calls `part_one`, passing the input, and prints what comes back.
3. It does the same with `part_two`.

**`part_one` and `part_two` are where you write your solution.** Each one takes
the input and returns the answer.

- `input: &str` is the whole file as text. The `&` means the function borrows
  it (reads it without taking ownership), so both parts can use the same input.
- `-> u64` means it returns an unsigned 64-bit number. If an answer can be
  negative, change it to `i64`. If it's text, change it to `String`.
- The starter code returns the number of lines in your input. That's not an
  answer. It's only there so your first run proves the input is loading. Replace
  it with your solution.
- The last line of a function, written without a semicolon, is what it returns.
  No `return` keyword needed.

You can add your own helper functions, `struct`s and `enum`s anywhere in the file.

## Two Parts Per Day

Each day's puzzle has two parts, and each part is worth a star.

- **Part 1** is shown first. Write `part_one`, run it, and submit the answer on
  the website.
- **Part 2** appears only after you solve part 1. It uses **the same input** but
  changes the rules. Write `part_two` then.

Both parts usually need the input broken up the same way, so a `parse` function
that both call is common:

```rust
fn parse(input: &str) -> Vec<u64> {
    input.lines().map(|line| line.parse().unwrap()).collect()
}

fn part_one(input: &str) -> u64 {
    let numbers = parse(input);
    ...
}
```

## Starting a New Day

```sh
cargo new-day 2
```

This creates `src/bin/day02.rs` (the same starter as above) and downloads your
input to `inputs/day02.txt`. Then run it:

```sh
cargo run --bin day02
```

If you don't want to use the tool, do it by hand instead:

1. Copy `src/bin/day01.rs` to `src/bin/day02.rs` and change `day01` to `day02`
   in both places on the `read_to_string` line.
2. Copy the input from `adventofcode.com/2026/day/2/input` into `inputs/day02.txt`.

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

It should print `Saved .../inputs/day01.txt`.

The cookie typically lasts about a month. If downloads start failing, copy a
fresh one and run `cargo setup` again. Treat it like a password: anyone with it
can use your Advent of Code account.

## All the Commands

| Command | What it does |
| --- | --- |
| `cargo run --bin day01` | runs day 1 |
| `cargo new-day 2` | creates day 2's file and downloads its input |
| `cargo download 2` | downloads day 2's input only |
| `cargo setup` | saves your session cookie (one time) |
| `cargo clippy` | suggests more idiomatic Rust (great for learning) |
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

## Optional: Testing Against the Example

Every puzzle includes a small example with its answer. When your real answer is
wrong, checking your code against the example is the fastest way to find the
bug. Add this to the bottom of your day file:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "paste the example here";

    #[test]
    fn part_one_solves_example() {
        assert_eq!(part_one(EXAMPLE), 142);
    }
}
```

Replace `142` with the example's answer from the puzzle, then run:

```sh
cargo test --bin day01
```

- `#[cfg(test)]` means this block only exists when you run `cargo test`.
- `use super::*` lets the tests see `part_one` and `part_two`.
- If the example contains quotes or backslashes, use a raw string:
  `r#"..."#`.

## When the Compiler Complains

Read the whole error, including the `help:` lines. They often contain the exact
fix. Fighting the borrow checker is normal at first and gets easier quickly.

## Saving Your Work

```sh
git add src/bin/day01.rs
git commit -m "Day 1"
git push
```

## Learning Resources

- **The Rust Book** (doc.rust-lang.org/book): read chapters 1–8 over the month.
- **Rust by Example** (doc.rust-lang.org/rust-by-example): short runnable examples.
- **`rustup doc --std`**: the standard library docs, offline. The `str` and
  `Iterator` pages are the most useful for these puzzles.
