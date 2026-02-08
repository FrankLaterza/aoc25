use core::num;
use std::fmt::format;

pub fn solve(input: String) -> String {
    let mut lines = input.lines();
    let mut numbers: Vec<Vec<i64>> = Vec::new();
    let mut sum: i64 = 0;

    // we only need the first 4 lines
    for line in lines.by_ref().take(4) {
        numbers.push(line
            .split_whitespace()
            .map(|s| s.parse::<i64>().unwrap())
            .collect());
    }

    // the last line is a bunch of + or *
    let ops = lines.last().unwrap()
        .split_whitespace()
        .collect::<Vec<&str>>();

    let maxlines = ops.len();
    println!("{maxlines}");

    for x in 0..maxlines {
        let result = match ops[x] {
            "+" => numbers[0][x] + numbers[1][x] + numbers[2][x] + numbers[3][x] ,
            "*" => numbers[0][x] * numbers[1][x] * numbers[2][x] * numbers[3][x] ,
            _ => 0
        };
        println!("Line {}: [{}, {}, {}] {} = {}", x, numbers[0][x], numbers[1][x], numbers[2][x], ops[x], result);
        sum += result;
        println!("Running sum: {}", sum);
    }
    
    format!("{sum}")
}