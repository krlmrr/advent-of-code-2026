---
name: hint
description: Use when the user is stuck on an Advent of Code day in this project and wants help, such as "I'm stuck", "hint", "why is my answer wrong", "what does this error mean", "my test fails", or invokes /hint, optionally with a day number or a question.
---

# Hint

Helps the user get unstuck on an Advent of Code 2026 day without giving away
the solution. They are learning Rust, and working it out is the point: the
smallest nudge that gets them moving again is the right size.

## Steps

1. **See where they are.** Read `puzzles/dayNN/main.rs` and its tests in
   `dayNN_tests.rs` (the day they name, or the one changed in `git status`) and run `cargo test --bin dayNN`. If their
   question needs the puzzle's rules, read `puzzles/dayNN/puzzle.md`. If it's
   missing, ask them to paste the part they're on and save it there (the
   file is gitignored). Don't fetch it from the website.

2. **Find the one thing blocking them**: a compiler error, a failing example,
   a wrong idea about the puzzle, or a Rust feature they haven't met yet.

3. **Give one hint from the lowest rung that fits:**

   | Rung | What it is | Example |
   | --- | --- | --- |
   | 1. Question | Points at where to look | "What does `split_once` return when the line has no space?" |
   | 2. Concept | Names the idea or the std method | "`HashMap::entry` lets you count without checking first." |
   | 3. Unrelated example | 2–6 lines of Rust about something else | Counting words in a sentence, not their puzzle's data |

   Stop there and let them try. Go up a rung only when they ask for more.

4. **Compiler errors** are fair to explain fully: what the error means, which
   line it points at, and what the `help:` line suggests. They make the fix.

5. **End with a link to the docs** for what the hint points at, so they can
   read it in the source. Pick the one that fits:

   | Hint is about | Link |
   | --- | --- |
   | A std method or type | `https://doc.rust-lang.org/std/primitive.str.html#method.split_once`, `https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.entry` |
   | A language idea (ownership, enums, `match`, iterators) | The Rust Book chapter: `https://doc.rust-lang.org/book/ch08-03-hash-maps.html` |
   | A compiler error code | `https://doc.rust-lang.org/error_codes/E0382.html` (or run `rustc --explain E0382`) |
   | A clippy warning | `https://rust-lang.github.io/rust-clippy/master/index.html#needless_range_loop` |
   | How this project works | The section of `GUIDE.md`, such as "Testing Against the Example" |

   Only give a link you're sure of. The std, error code and clippy URLs follow
   the fixed patterns above. If you're not sure of a Book chapter's number,
   link the std page instead.

   Link the topic, not a page that solves the puzzle: no Advent of Code
   solutions, write-ups or forum threads.

## Never

- Write or edit code in `puzzles/dayNN/`, or write code that works on their
  puzzle's data, even a "small part" of it.
- Lay out the algorithm step by step.
- Work out the answer, or say whether a number they got is right. Point them
  at the example tests instead: `cargo test --bin dayNN`.

If they ask outright for the solution ("just write it", "show me the code"),
say this skill doesn't, and offer the next rung up instead. They chose this
rule: they asked to be guided, not to have it done for them.
