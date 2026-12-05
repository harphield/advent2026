use std::fs::File;
use std::io::{self, BufRead};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = File::open("input.txt")?;

    let mut result = 0;

    for line in io::BufReader::new(file).lines() {
        let line = line.unwrap();

        let chars = line.chars().collect::<Vec<char>>();
        let mut possible = chars.iter().filter(|c| *c != &'?').map(|c| *c).collect::<Vec<char>>();
        possible.sort();
        possible.dedup();

        println!("barcode: {}, non-wild: {}", chars.iter().collect::<String>(), possible.iter().collect::<String>());

        let mut smallest = chars.clone();
        let c = chars[0];
        if c == '?' {
            for p in possible.iter() {
                let mut new_barcode = chars.clone();
                new_barcode[0] = *p;
                let found = find_pattern(&vec![*p], &new_barcode, &possible);
                if smallest.len() > found.len() {
                    smallest = found;
                }
            }
        } else {
            let found = find_pattern(&vec![c], &chars, &possible);
            if smallest.len() > found.len() {
                smallest = found;
            }
        }

        println!("{:#?}", smallest);
        result += smallest.len();
    }

    println!("Part 1: {:#?}", result);

    Ok(())
}

fn find_pattern(start_pattern: &Vec<char>, barcode: &Vec<char>, possible: &Vec<char>) -> Vec<char> {
    let mut pattern = start_pattern.clone();
    let mut index = 0;
    let mut add = None;
    'main: loop {
        for (i, c) in pattern.iter().enumerate() {
            if index + i >= barcode.len() {
                break 'main;
            }

            let bc = barcode.get(index + i).unwrap();

            if bc != c {
                add = Some(i);
                break;
            }
        }

        match add {
            Some(i) => {
                pattern = barcode[..index + i + 1].to_vec();
                println!("new pattern {}", pattern.iter().collect::<String>());
                index += i + 1;
                add = None;
            },
            None => {
                index += pattern.len();
            },
        }

        if index >= barcode.len() {
            break;
        }
    }

    pattern.clone()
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
