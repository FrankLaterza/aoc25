use std::env;
use std::fs;

mod day1;
mod day11;
mod day2;
mod day3;
mod day5;
mod day6;

fn main() {
    let args: Vec<String> = env::args().collect();

    let day: u32 = args[1].parse().unwrap_or_else(|_| {
        eprintln!("error: day must be a number");
        std::process::exit(1);
    });

    // Determine input file path
    let input_path = if args.len() >= 3 {
        args[2].clone()
    } else {
        format!("inputs/day{}.txt", day)
    };

    // Read input file
    let input = fs::read_to_string(&input_path).unwrap_or_else(|err| {
        eprintln!("error reading input file '{}': {}", input_path, err);
        std::process::exit(1);
    });

    // Run the appropriate day's solution
    let result = match day {
        1 => day1::solve(input),
        2 => day2::solve(input),
        3 => day3::solve(input),
        5 => day5::solve(input),
        6 => day6::solve(input),
        11 => day11::solve(input),
        _ => {
            eprintln!("day {} not implemented yet", day);
            std::process::exit(1);
        }
    };

    println!("day {} result: {}", day, result);
}
