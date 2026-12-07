use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = File::open("input.txt")?;

    let mut result = 0;

    let mut done: HashMap<String, usize> = HashMap::new();

    let mut part2 = String::new();

    for line in io::BufReader::new(file).lines() {
        let line = line.unwrap();
        part2.push_str(&line);

        if let Some(v) = done.get(&line) {
            result += v;
            continue;
        }

        let chars = line.chars().collect::<Vec<char>>();

        let mut possible = chars
            .iter()
            .filter(|c| *c != &'?')
            .copied()
            .collect::<Vec<char>>();

        possible.sort();
        possible.dedup();

        let mut smallest = chars.clone();
        let c = chars[0];
        if c == '?' && !possible.is_empty() {
            for p in possible.iter() {
                let mut new_barcode = chars.clone();
                new_barcode[0] = *p;
                let found = find_pattern(&[*p], 0, &new_barcode, &possible);
                if smallest.len() > found.len() {
                    smallest = found;
                }
            }
        } else {
            let found = find_pattern(&[c], 0, &chars, &possible);
            if smallest.len() > found.len() {
                smallest = found;
            }
        }

        done.insert(line, smallest.len());
        result += smallest.len();
    }

    println!("Part 1: {:#?}", result);

    // part 2
    let mut index = 0;
    let mut length = 1;
    loop {
        if index + length >= part2.len() {
            break;
        }

        let a = part2.chars().nth(index).unwrap();
        let b = part2.chars().nth(index + length).unwrap();

        if a != '?' && b != '?' && a != b {
            // conflict
            length += 1;

            if length == part2.len() {
                break;
            }

            index = 0;
        }

        index += 1;
    }

    println!("Part 2: {:#?}", length);

    Ok(())
}

fn find_pattern(
    start_pattern: &[char],
    start_index: usize,
    barcode: &[char],
    possible: &Vec<char>,
) -> Vec<char> {
    let mut pattern = start_pattern.to_vec();
    let mut index = start_index;
    let mut add = None;
    'main: loop {
        for (i, c) in pattern.iter().enumerate() {
            if index + i >= barcode.len() {
                break 'main;
            }

            let bc = barcode.get(index + i).unwrap();

            if bc == &'?' && !possible.is_empty() {
                let mut smallest = barcode.to_vec();
                for p in possible.iter() {
                    let mut new_barcode = barcode.to_vec();
                    new_barcode[index + i] = *p;
                    let found = find_pattern(&pattern, index, &new_barcode, possible);
                    if smallest.len() > found.len() {
                        smallest = found;
                    }
                }
                pattern = smallest;
                break 'main;
            }

            if bc != c {
                add = Some(i);
                break;
            }
        }

        match add {
            Some(_) => {
                pattern = barcode[..index + 1].to_vec();
                index = 0;
                add = None;
            }
            None => {
                index += pattern.len();
            }
        }

        if index >= barcode.len() {
            break;
        }
    }

    pattern.clone()
}
