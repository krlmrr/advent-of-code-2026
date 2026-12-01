# How This Project Works

A guide to keep open while you get the hang of things.

## The Layout

```
advent-of-code-2026/
├── Cargo.toml          project settings and dependencies (like package.json)
├── Cargo.lock          exact dependency versions (managed by cargo, don't edit)
├── .cargo/config.toml  defines the shortcuts: cargo setup / scaffold / download / solve
├── .aoc-session        your session cookie, created by `cargo setup` (never committed)
├── inputs/             your puzzle inputs: 01.txt, 02.txt, ... (never committed)
└── src/
    ├── lib.rs          shared code that every day can use
    └── bin/
        ├── 01.rs       day 1 (your code goes here)
        ├── 02.rs       day 2, and so on
        ├── setup.rs    helper tool (optional, you never need to open it)
        ├── scaffold.rs helper tool (optional, you never need to open it)
        └── download.rs helper tool (optional, you never need to open it)
```

**Every file in `src/bin/` is its own small program.** `01.rs` doesn't know about
`02.rs`, so each day is separate, and a broken day 5 won't stop day 6 from
compiling.

**`lib.rs` is the shared part.** Right now it reads your input file, times your
answers and prints them. Later you can put code you reuse across days here (see
"Sharing Code Between Days" below).

## Two Parts Per Day

Each day is one puzzle with two parts. Each part is worth a star.

- **Part 1** is shown first. Solve it and submit the answer.
- **Part 2** only appears after you've solved part 1. It uses **the same input**
  but changes the rules or raises the stakes.

They match the two functions in your day file: `part_one` and `part_two`. Until
you write `part_two`, it returns `None` and shows as "unsolved".

Both parts usually need the same parsing, so a common pattern is a `parse`
function that both parts call:

```rust
fn parse(input: &str) -> Vec<u64> {
    ...
}

pub fn part_one(input: &str) -> Option<u64> {
    let numbers = parse(input);
    ...
}

pub fn part_two(input: &str) -> Option<u64> {
    let numbers = parse(input);
    ...
}
```

## Starting a New Day

### The Manual Way (No Tools Needed)

1. Copy the previous day:
   ```sh
   cp src/bin/01.rs src/bin/02.rs
   ```
2. In `02.rs`, change the first line to `advent_of_code_2026::day!(2);`
   and clear out the old code (keep the shape of `part_one` and `part_two`).
3. Open `https://adventofcode.com/2026/day/2/input` in your browser, copy
   everything, and paste it into a new file `inputs/02.txt`.

### The Shortcut Way (Optional)

The helper tools do the same steps for you:

| Command | What it does |
| --- | --- |
| `cargo setup` | one time only: saves your session cookie (see the next section) |
| `cargo scaffold 2` | creates `src/bin/02.rs` from a blank template and downloads the input |
| `cargo download 2` | downloads the input only (for when the day file already exists) |

Downloading needs your session cookie. See the next section.

## Getting Your Session Cookie

The download tool needs your **session cookie**: a long string of letters and
numbers that adventofcode.com stores in your browser once you're logged in. It's
how the site knows the request is coming from you, which matters because every
person gets a different puzzle input.

### Step 1: Copy the Cookie From Your Browser

**Chrome, Arc, Brave or Edge**

1. Go to adventofcode.com and make sure you're logged in.
2. Press **Cmd+Option+I** to open DevTools.
3. Click the **Application** tab at the top. If you can't see it, click `»` to
   show more tabs.
4. In the left sidebar, open **Cookies** and click `https://adventofcode.com`.
5. Find the row named **`session`**, double-click its **Value** to select it,
   and copy it.

**Safari**

1. Turn on developer tools first: **Safari → Settings → Advanced**, then check
   **"Show features for web developers"**.
2. Go to adventofcode.com while logged in and press **Cmd+Option+I**.
3. Open the **Storage** tab, then **Cookies**, and copy the value of **`session`**.

**Firefox**

1. Go to adventofcode.com while logged in and press **Cmd+Option+I**.
2. Open the **Storage** tab, then **Cookies** → `https://adventofcode.com`, and
   copy the value of **`session`**.

### Step 2: Save It in the Project

From the project folder, run:

```sh
cargo setup
```

Paste the cookie when it asks and press Enter. It saves the cookie to a file
named `.aoc-session` in the project folder.

Git ignores this file (it's listed in `.gitignore`), so it's never committed or
pushed to GitHub. The leading `.` makes it a hidden file, so you won't see it in
Finder or a plain `ls`. Use `ls -a` to check that it's there.

Press Enter without pasting anything and it creates an empty `.aoc-session` for
you to fill in later. Run `cargo setup` again at any time to replace the cookie.

### Step 3: Check That It Works

```sh
cargo download 1
```

It should print `Saved .../inputs/01.txt`. If it fails, the message tells you
which problem you hit:

| Message | Fix |
| --- | --- |
| `no session cookie found in ...` | run `cargo setup` |
| `... is empty` | run `cargo setup` and paste the cookie |
| `download failed ...` | the cookie is wrong or expired, or the puzzle isn't unlocked yet |

### Good to Know

- **It typically lasts about a month.** If downloads start failing later in
  December, copy a fresh one the same way and run `cargo setup` again.
- **Downloads fail before a puzzle unlocks.** New puzzles appear at midnight
  US Eastern time (11 PM Central).
- **Treat it like a password.** Anyone who has it can use your Advent of Code
  account. Never paste it into your code. Before committing, `git status` should
  never list `.aoc-session`.

## The Daily Loop

```sh
cargo solve 02          # run on your real input and print the answers
```

Note that `solve` takes the two-digit day (`02`), the same as the file name.

Write some code, run `cargo solve`, and submit the answer on the website. If
it's wrong, see "Optional: Testing Against the Example" below.

## Reading the Day File

```rust
advent_of_code_2026::day!(1);
```

This is a **macro** from `lib.rs`: the wiring that turns your file into a
runnable program. It isn't your solution, and you never put code in it. It
writes `main()` for you, which does roughly this:

```rust
fn main() {
    let input = read_input(1);
    println!("{:?}", part_one(&input));
    println!("{:?}", part_two(&input));
}
```

In other words, it reads `inputs/01.txt`, hands the text to your two functions
as `input`, then times and prints what they return. Leave it alone apart from
the day number. Your solution goes in `part_one` and `part_two`.

```rust
pub fn part_one(_input: &str) -> Option<u64> {
    None
}
```

- **`&str`** is your whole input file as text. Your function borrows it (reads
  it) but doesn't own it.
- **`Option<u64>`** means "either `Some(answer)` or `None`". Return
  `Some(total)` once you have an answer.
- **`u64`** is an unsigned 64-bit integer. If answers can go negative, change it
  to `i64`. If the answer is text, use `String`.
- **The `_` in `_input`** tells Rust "I know this is unused." Rename it to
  `input` once you use it.
- **No `return` needed:** the last expression in a function, written without a
  semicolon, is the return value.

## Optional: Testing Against the Example

Every puzzle includes a small example with its answer. When your real answer is
wrong, checking your code against that example is the fastest way to find the
bug, because it's small enough to work through by hand.

Add this to the bottom of your day file:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "paste the example here";

    #[test]
    fn part_one_solves_example() {
        assert_eq!(part_one(EXAMPLE), Some(142));
    }
}
```

Then run it:

```sh
cargo test --bin 02
```

- **`#[cfg(test)]`** means this block only exists when you run `cargo test`, so
  it never affects `cargo solve`.
- **`use super::*`** brings your `part_one` and `part_two` into the tests.
- Paste the puzzle's example input between the quotes of `EXAMPLE`. A multi-line
  string is fine. If the example contains quotes or backslashes, use a raw
  string: `r"..."` (or `r#"..."#` if it contains `"`).
- Replace `142` with the answer the puzzle gives for the example.
- For part two, add a second `#[test]` function that calls `part_two`.

## Rust Patterns You'll Use Constantly

Breaking input apart:

```rust
input.lines()                  // one item per line
line.split_whitespace()        // words separated by any spaces
line.split(',')                // split on a character
line.split_once(" -> ")        // Some((left, right)) for exactly two pieces
line.chars()                   // one character at a time
input.split("\n\n")            // blocks separated by blank lines
```

Turning text into numbers:

```rust
let number: u64 = text.parse().unwrap();
```

`.parse()` returns a `Result` because it can fail. `.unwrap()` means "crash if
it failed", which is fine for puzzle input you trust.

Loops vs. iterators: both are fine, so use whichever you can read.

```rust
let mut total = 0;
for line in input.lines() {
    total += line.len() as u64;
}
Some(total)
```

```rust
Some(input.lines().map(|line| line.len() as u64).sum())
```

- **`let mut`**: variables can't change unless you mark them `mut`.
- **`|line| ...`** is a closure, a small inline function.
- **Iterators** (`.map`, `.filter`, `.sum`, `.max`, `.count`) are worth learning
  early. They replace most loops.

Collections you'll reach for:

| Type | Use it for |
| --- | --- |
| `Vec<T>` | a list |
| `HashMap<K, V>` | lookups by key |
| `HashSet<T>` | "have I seen this before?" |
| `VecDeque<T>` | a queue (breadth-first search) |

Import the hash and queue types at the top of the file:

```rust
use std::collections::{HashMap, HashSet, VecDeque};
```

## Sharing Code Between Days

Don't do this up front. Wait until you notice yourself copying the same code a
second time. Then:

1. Create `src/grid.rs` (for example) and make the things you want to share `pub`.
2. Add `pub mod grid;` to `src/lib.rs`.
3. Use it from any day:
   ```rust
   use advent_of_code_2026::grid::Grid;
   ```

## Adding Libraries

```sh
cargo add itertools
```

This adds it to `Cargo.toml`, and every day can use it.

## Useful Commands

| Command | What it does |
| --- | --- |
| `cargo test --bin 01` | run day 1's tests, if you added any |
| `cargo solve 01` | run day 1 on the real input |
| `cargo clippy --bin 01` | suggests more idiomatic Rust (great for learning) |
| `cargo fmt` | formats all your code |
| `rustup doc --std` | opens the standard library docs offline |

## When the Compiler Complains

Read the whole error, including the `help:` lines. They often contain the exact
fix. Fighting the borrow checker is normal at first, and it gets easier quickly.

## Saving Your Work

```sh
git add src/bin/01.rs
git commit -m "Day 1"
git push
```

Your `inputs/` folder is ignored by git on purpose: the Advent of Code author
asks people not to publish puzzle inputs.

## Learning Resources

- **The Rust Book** (doc.rust-lang.org/book): read chapters 1–8 over the month.
- **Rust by Example** (doc.rust-lang.org/rust-by-example): short runnable examples.
- **Standard library docs**: the `str` and `Iterator` pages are the most useful
  for these puzzles.
