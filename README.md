# Advent of Code 2026

My Advent of Code 2026 solutions, written while learning Rust. Each day has
its own folder in `puzzles/`, with its code in `main.rs`.

```sh
cargo setup              # one time: save your adventofcode.com session cookie
cargo new-day 2          # create puzzles/day02/ and download the input
cargo run --bin day02    # run it
```

New to the project? Read [GUIDE.md](GUIDE.md).

In Claude Code, the skills in `.agents/skills/` run each day for you:
`/new-day` (starts the day after your last one), `/part-two`, `/hint` and
`/done`.

Puzzle inputs, examples, puzzle text and the session cookie are gitignored.
