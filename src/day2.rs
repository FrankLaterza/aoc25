fn is_pattern(str: &str) -> bool {
    let n = str.len();
    let input = str.as_bytes();
    for m in 1..=(n/2) {
        if input.chunks(m).all(|chunk| chunk == &input[0..m]) {
            return true;
        }
    }
    false
}

pub fn solve(input: String) -> String {
    let ranges = input.split(',');
    let mut sum = 0;

    for x in ranges {
        let mut range_split = x.split('-');
        let low: i64 = range_split.next().unwrap().parse().unwrap();
        let high: i64 = range_split.next().unwrap().parse().unwrap();
        for x in low..=high {
            if is_pattern(&x.to_string().as_str()) { sum += x; }
        }
    }
    sum.to_string()
}
