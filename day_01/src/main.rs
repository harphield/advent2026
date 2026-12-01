use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = File::open("input.txt")?;

    let mut map: HashMap<u32, u32> = HashMap::new();

    for line in io::BufReader::new(file).lines() {
        let line = line.unwrap();

        let number = line.parse::<u32>().unwrap();

        *map.entry(number).or_insert(0) += 1;
    }

    let mut entries: Vec<(u32, u32)> = map.into_iter().collect::<Vec<(u32, u32)>>();

    entries.sort_by_key(|e| e.1);

    // most common
    let result = entries
        .iter()
        .rev()
        .take(3)
        .map(|&(k, _)| k)
        .product::<u32>();

    println!("{:#?}", result);

    // least common
    let result = entries.iter().take(3).map(|&(k, _)| k).product::<u32>();

    println!("{:#?}", result);

    Ok(())
}
