use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = File::open("input.txt")?;

    let mut result = 0;

    let mut done: HashMap<String, usize> = HashMap::new();

    for line in io::BufReader::new(file).lines() {
        let line = line.unwrap();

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

        println!(
            "barcode: {}, non-wild: {}",
            chars.iter().collect::<String>(),
            possible.iter().collect::<String>()
        );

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

        println!("{:#?}", smallest);
        done.insert(line, smallest.len());
        result += smallest.len();
    }

    println!("Part 1: {:#?}", result);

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
