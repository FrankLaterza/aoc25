pub fn solve(input: String) -> String {
    let mut lines = input.lines();
    let mut fruits: Vec<u64> = Vec::new();
    let mut ranges: Vec<(u64, u64)> = Vec::new();
    let mut fresh = 0;

    for line in lines.by_ref() {
        if line.is_empty() {
            break;
        }
        let lowhi: Vec<&str> = line.split('-').collect();
        let low = lowhi[0].parse().unwrap();
        let hi = lowhi[1].parse().unwrap();
        ranges.push((low, hi));
    }

    for line in lines {
        if let Ok(num) = line.trim().parse() {
            fruits.push(num);
        }
    }

    ranges.sort_by_key(|r| r.0);

    let mut merged: Vec<(u64, u64)> = Vec::new();
    for (low, hi) in ranges {
        if merged.is_empty() {
            merged.push((low, hi));
        } else {
            let last_idx = merged.len() - 1;
            let (last_low, last_hi) = merged[last_idx];

            if low <= last_hi + 1 {
                merged[last_idx] = (last_low, last_hi.max(hi));
            } else {
                merged.push((low, hi));
            }
        }
    }

    for fruit in fruits {
        match merged.binary_search_by(|(low, hi)| {
            if fruit < *low {
                std::cmp::Ordering::Greater
            } else if fruit > *hi {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Equal
            }
        }) {
            Ok(_) => fresh += 1,
            Err(_) => {}
        }
    }

    let mut sum = 0;
    for (low, hi) in &merged {
        sum += hi - low + 1;
    }
    println!("day2 {sum}");

    format!("{}", fresh)
}
