use std::fmt::Display;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Instant;

#[macro_export]
macro_rules! solution {
    ($day:expr) => {
        fn main() {
            $crate::run($day, part_one, part_two);
        }
    };
}

pub fn input_path(day: u8) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(format!("{day:02}.txt"))
}

pub fn read_input(day: u8) -> String {
    let path = input_path(day);

    fs::read_to_string(&path).unwrap_or_else(|error| {
        panic!(
            "could not read {}: {error} (run `cargo download {day}`)",
            path.display()
        )
    })
}

pub fn run<PartOne, PartTwo>(
    day: u8,
    part_one: impl Fn(&str) -> Option<PartOne>,
    part_two: impl Fn(&str) -> Option<PartTwo>,
) where
    PartOne: Display,
    PartTwo: Display,
{
    let input = read_input(day);

    println!("Day {day:02}");
    report(1, || part_one(&input));
    report(2, || part_two(&input));
}

fn report<Answer: Display>(part: u8, solve: impl FnOnce() -> Option<Answer>) {
    let started = Instant::now();
    let answer = solve();
    let elapsed = started.elapsed();

    match answer {
        Some(answer) => println!("  Part {part}: {answer} ({elapsed:.2?})"),
        None => println!("  Part {part}: unsolved"),
    }
}

pub fn parse_day(argument: Option<String>) -> u8 {
    argument
        .and_then(|value| value.parse().ok())
        .filter(|day| (1..=25).contains(day))
        .unwrap_or_else(|| {
            eprintln!("usage: cargo <command> <day 1-25>");
            std::process::exit(1)
        })
}

pub fn session_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".aoc-session")
}

fn read_session() -> Result<String, String> {
    let path = session_path();

    let session = fs::read_to_string(&path)
        .map_err(|_| {
            format!(
                "no session cookie found in {}; run `cargo setup`",
                path.display()
            )
        })?
        .trim()
        .to_string();

    if session.is_empty() {
        return Err(format!("{} is empty; skipping download", path.display()));
    }

    Ok(session)
}

pub fn download_input(day: u8) -> Result<(), String> {
    let session = read_session()?;

    let mut curl = Command::new("curl")
        .args(["--silent", "--show-error", "--fail", "--header", "@-"])
        .args(["--user-agent", "advent_of_code_2026 rust scaffold"])
        .arg(format!("https://adventofcode.com/2026/day/{day}/input"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|error| format!("could not run curl: {error}"))?;

    curl.stdin
        .take()
        .expect("curl stdin is piped")
        .write_all(format!("Cookie: session={session}\n").as_bytes())
        .map_err(|error| format!("could not send session to curl: {error}"))?;

    let output = curl
        .wait_with_output()
        .map_err(|error| format!("curl failed: {error}"))?;

    if !output.status.success() {
        return Err(format!(
            "download failed for day {day} (is the puzzle unlocked and the session valid?)"
        ));
    }

    fs::write(input_path(day), output.stdout)
        .map_err(|error| format!("could not write input: {error}"))
}
