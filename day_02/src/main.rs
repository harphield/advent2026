use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = File::open("input.txt")?;

    let roygbv = "roygbv";

    let mut program = String::new();
    for line in io::BufReader::new(file).lines() {
        program.push_str(&line.unwrap());
    }

    let mut final_distance = 0;
    let mut start_char = 'r';
    for c in program.chars() {
        final_distance += find_distance(roygbv, &start_char, &c);
        start_char = c;
    }

    println!("Part 1: {}", final_distance);

    // Part 2
    let mut counts: HashMap<char, usize> = HashMap::new();
    for c in program.chars() {
        *counts.entry(c).or_default() += 1;
    }

    let best_order = "rvbgyo";
    final_distance = 0;
    let mut switch = 1; // we jump by 1 normally
    let last_char = program.chars().next_back().unwrap();

    for c in best_order.chars() {
        match counts.get(&c) {
            Some(count) => {
                final_distance += *count as u32 * 6;

                if c != last_char {
                    final_distance -= switch;
                    switch = 1; // back to the beginning
                }
            }
            None => switch += 1,
        }
    }

    println!("Part 2: {}", final_distance);

    Ok(())
}

fn find_distance(pattern: &str, start: &char, end: &char) -> u32 {
    let start_position = pattern.find(*start).unwrap() as u32;
    let end_position = pattern.find(*end).unwrap() as u32;

    let len = pattern.len() as u32;
    let distance = (end_position + len - start_position) % len;

    if distance == 0 { len } else { distance }
}
