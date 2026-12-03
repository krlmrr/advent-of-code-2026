use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

pub fn project_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("tools lives inside the project folder")
        .to_path_buf()
}

pub fn session_path() -> PathBuf {
    project_root().join(".aoc-session")
}

pub fn day_dir(day: u8) -> PathBuf {
    project_root().join("puzzles").join(format!("day{day:02}"))
}

pub fn input_path(day: u8) -> PathBuf {
    day_dir(day).join("input.txt")
}

pub fn example_path(day: u8) -> PathBuf {
    day_dir(day).join("examples").join("example.txt")
}

pub fn day_path(day: u8) -> PathBuf {
    day_dir(day).join("main.rs")
}

pub fn day_tests_path(day: u8) -> PathBuf {
    day_dir(day).join(format!("day{day:02}_tests.rs"))
}

pub fn cargo_manifest_path() -> PathBuf {
    project_root().join("Cargo.toml")
}

pub fn parse_day(argument: Option<String>) -> u8 {
    argument
        .and_then(|value| value.parse().ok())
        .filter(|day| (1..=25).contains(day))
        .unwrap_or_else(|| {
            eprintln!("usage: cargo <command> <day number, e.g. 2>");
            std::process::exit(1)
        })
}

fn read_session() -> Result<String, String> {
    let path = session_path();

    let session = fs::read_to_string(&path)
        .map_err(|_| "no session cookie saved yet; run `cargo setup`".to_string())?
        .trim()
        .to_string();

    if session.is_empty() {
        return Err(format!(
            "{} is empty; run `cargo setup` and paste your cookie",
            path.display()
        ));
    }

    Ok(session)
}

pub fn download_input(day: u8) -> Result<(), String> {
    let session = read_session()?;

    let mut curl = Command::new("curl")
        .args(["--silent", "--show-error", "--fail", "--header", "@-"])
        .args(["--user-agent", "advent_of_code_2026 rust tools"])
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
            "download failed for day {day} (is the puzzle unlocked and your cookie current?)"
        ));
    }

    fs::write(input_path(day), output.stdout)
        .map_err(|error| format!("could not write input: {error}"))
}
