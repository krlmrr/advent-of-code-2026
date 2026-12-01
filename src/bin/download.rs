use advent_of_code_2026::{download_input, input_path, parse_day};

fn main() {
    let day = parse_day(std::env::args().nth(1));

    if let Err(message) = download_input(day) {
        eprintln!("{message}");
        std::process::exit(1);
    }

    println!("Saved {}", input_path(day).display());
}
