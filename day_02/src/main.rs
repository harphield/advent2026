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

    println!("{}", final_distance);

    Ok(())
}

fn find_distance(pattern: &str, start: &char, end: &char) -> u32 {
    let start_position = pattern.find(*start).unwrap() as u32;
    let end_position = pattern.find(*end).unwrap() as u32;

    let len = pattern.len() as u32;
    let distance = (end_position + len - start_position) % len;

    if distance == 0 { len } else { distance }
}
