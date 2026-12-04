use std::fs::File;
use std::io::{self, BufRead};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = File::open("input.txt")?;

    let mut result = 0;

    for line in io::BufReader::new(file).lines() {
        let line = line.unwrap();

        let chars = line.chars().collect::<Vec<char>>();

        print_barcode(&chars, chars.len());
    }

    println!("Part 1: {:#?}", result);

    Ok(())
}

fn print_barcode(instruction: &[char], length: usize) {
    let mut s = String::new();

    let mut i = 0;
    loop {
        s.push(instruction[i]);

        if s.len() >= length {
            break;
        }

        i += 1;

        if i >= instruction.len() {
            i = 0;
        }
    }

    println!("{}", s);
}
