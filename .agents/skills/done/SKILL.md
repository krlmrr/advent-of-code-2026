---
name: done
description: Use when the user has finished an Advent of Code day (or part of one) in this project and wants to wrap it up, such as "done", "I'm done with day 2", "ship today's day", or invokes /done, optionally with a day number.
---

# Done

Wraps up an Advent of Code 2026 day: lint, commit, push, then `cargo clean`.
The user is learning Rust and writes every solution themselves, so this skill
reports problems in their code but never edits it.

## Steps

1. **Pick the day.** Use the number the user gave. Otherwise run
   `git status --short puzzles/` and use the one changed or untracked day
   file. If there are several or none, ask which day.

2. **Lint**, the same check the pre-commit hook runs:

   ```sh
   cargo clippy --quiet --workspace --all-targets -- --deny warnings
   ```

   If it reports anything, stop here. List each warning with its line and a
   one-sentence explanation of what the rule wants, then let the user fix it
   and run `/done` again. Don't edit the day's code, and don't skip the
   hook with `--no-verify`.

3. **Commit** only the day file, plus `Cargo.toml` if it has the day's new
   `[[bin]]` entry (`cargo new-day` adds it):

   ```sh
   git add puzzles/dayNN/main.rs puzzles/dayNN/dayNN_tests.rs Cargo.toml
   ```

   Message, matching the repo's history:
   - `Solve day N` when `solve_part_two` has been written
   - `Solve day N part 1` when `solve_part_two` is still the starter: the
     `// Write your part two solution here` comment and `0`

   End the message with the `Co-Authored-By` trailer the session asks for,
   as earlier commits in this repo do.

   If `git status` shows other changes, name them in the report and leave
   them unstaged. Never stage `input.txt`, `puzzle.md`,
   `examples/` or `.aoc-session`.

4. **Push** to the current branch's upstream with `git push`. If it is
   rejected, report the error and stop. Never force-push.

5. **Clean** the build folder to free disk space:

   ```sh
   cargo clean
   ```

6. **Report** in a few lines: the commit hash and message, that it was pushed,
   the space `cargo clean` freed, and any other changes left uncommitted.
