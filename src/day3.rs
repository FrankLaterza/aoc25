#[derive(Clone)]
struct ValIdx {
    val: u32,
    idx: usize,
}

fn get_biggest_x(nums: Vec<u32>, size: usize) -> u64 {
    let mut list = Vec::new();

    // build the pairs
    for (idx, val) in nums.iter().enumerate() {
        let entry = ValIdx {
            val: *val,
            idx: idx,
        };
        list.push(entry);
    }

    //let len = nums.len();
    list.sort_by(|a, b| b.val.cmp(&a.val));
    let new_num = &list[0..size];
    let mut new_num = new_num.to_vec();
    new_num.sort_by(|a, b| a.idx.cmp(&b.idx));

    let num = new_num
        .iter()
        .map(|a| a.val.to_string())
        .collect::<String>()
        .parse()
        .unwrap();
    num
}

pub fn solve(input: String) -> String {
    let cells = input.lines();
    let mut sum = 0;

    for cell in cells {
        let nums = cell
            .trim_ascii_end()
            .chars()
            .map(|ch| ch.to_digit(10).unwrap())
            .collect::<Vec<u32>>();

        sum += get_biggest_x(nums, 2);
    }
    sum.to_string()
}

