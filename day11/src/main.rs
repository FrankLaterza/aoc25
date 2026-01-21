use std::collections::HashMap;
use std::collections::HashSet;

use std::fs;

fn get_input() -> String {
   fs::read_to_string("/Users/fank/code/rust/aoc25/day11/src/input.txt").unwrap()
}

// fills graph hash map
fn build_graph(graph: &mut HashMap<String, Vec<String>>, input: String) {
    let mut lines = input.lines();
    for line in lines {
        let device = line[0..3].to_string();
        let line = line.chars().skip(5).collect::<String>(); // remove the first 4 chars
        let attached= line.split(' '); // slit by the spaces
        let attach_list = attached.map(String::from).collect::<Vec<String>>();
        graph.insert(device, attach_list);
    }
}
fn count_outs(graph: &HashMap<String, Vec<String>>, curr: &str, mut flag: i32, visited: &mut HashSet<String>) -> i64 {
    if curr == "out" {
        return (flag == 0b11) as i64;
    }

    if visited.contains(curr) {
        return 0;
    }
    visited.insert(curr.to_string());

    if curr == "fft" {
        if flag & 0b10 != 0 {
            visited.remove(curr);
            return 0;
        }
        flag |= 0b10;
    }
    if curr == "dac" {
        if flag & 0b01 != 0 {
            visited.remove(curr);
            return 0;
        }
        flag |= 0b01;
    }

    let mut sum = 0;
    if let Some(attached) = graph.get(curr) {
        for s in attached {
            sum += count_outs(graph, s, flag, visited);
        }
    }

    visited.remove(curr);
    sum
}

fn main() {
    let input = get_input();
    let mut graph: HashMap<String, Vec<String>> = HashMap::new();
    build_graph(&mut graph, input);

    let mut visited = HashSet::new();
    let sum = count_outs(&graph, "svr", 0, &mut visited);
    println!("{}", sum);
}
