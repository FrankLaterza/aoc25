use std::fs;

fn get_input() -> String {
   fs::read_to_string("input.txt").unwrap()
}

fn day1(input: String) -> i32 {
    let lines = input.lines();
    let mut cnt: i32 = 0;
    let mut dial = 50;
    for l in lines {
        let mut m = l.to_string();
        let dir = m.chars().nth(0).unwrap();
        m.remove(0);
        let turns= m.parse::<i32>().unwrap();
        let moved_dial = match dir {
            'L' => dial - turns,
            'R' => dial + turns,
            _ => 0,
        };
        // if we cross the zero on L
        if moved_dial <= 0 && dial != 0 {
            cnt += 1;
        }
        cnt += (moved_dial/100).abs();
        println!("dir: {dir}, turns: {turns:04}, dial: {dial:04}, moved_dial: {moved_dial:04}, cnt: {cnt:04}");
        dial = moved_dial.rem_euclid(100);
    }
    cnt
}

fn main() {
    let input = get_input();
    println!("count: {}", day1(input));
}
