mod days;

use std::{env, fs, process::ExitCode};

fn main() -> ExitCode {
    let Some(day) = env::args().nth(1) else {
        eprintln!("usage: cargo run -- <day>");
        return ExitCode::FAILURE;
    };

    let Some(solve) = days::get(&day) else {
        eprintln!("no day {day} found");
        return ExitCode::FAILURE;
    };

    let input_path = format!("inputs/{day}.txt");
    let input = match fs::read_to_string(&input_path) {
        Ok(input) => input,
        Err(error) => {
            eprintln!("cannot read {input_path}: {error}");
            return ExitCode::FAILURE;
        }
    };

    solve(&input);
    ExitCode::SUCCESS
}
