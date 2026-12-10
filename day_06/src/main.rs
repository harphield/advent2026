use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead};
use std::vec;

use regex::Regex;

type GridMap = HashMap<u32, Vec<u32>>;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = File::open("input.txt")?;

    let re_main = Regex::new(r"([0-9]+)-([0-9,]+)").unwrap();
    let re_sub = Regex::new(r"([0-9]+),?").unwrap();

    let mut map: GridMap = HashMap::new();

    for line in io::BufReader::new(file).lines() {
        let line = line.unwrap();

        let main_caps = re_main.captures(&line).unwrap();
        let key = main_caps[1].parse::<u32>().unwrap();

        let mut values = re_sub
            .find_iter(&main_caps[2])
            .map(|m| m.as_str().replace(',', "").parse::<u32>().unwrap())
            .collect::<Vec<u32>>();

        // first fill values
        for v in values.iter() {
            let entry = map.entry(*v).or_default();
            entry.push(key);
        }

        let entry = map.entry(key).or_default();
        entry.append(&mut values);
        entry.sort();
        entry.dedup();
    }

    find_center(&map);

    Ok(())
}

fn find_center(map: &GridMap) {
    // find corners (they have 2 connections)
    // find edges (they have 3 connections)
    // put them in a denylist
    // go to all IDs that the edges connect to that are not in the denylist -> 1 row down
    // put those on the denylist as well
    // next go to all IDs that these connect to that are not on the denylist -> 2 rows down
    // rinse and repeat until you get 1 last ID

    let mut denylist = vec![];
    let mut current_row = vec![];
    let mut next_row = vec![];

    for (k, v) in map.iter() {
        if v.len() == 2 || v.len() == 3 {
            denylist.push(*k);

            if v.len() == 3 {
                current_row.push(*k);
            }
        }
    }

    loop {
        println!("{:?}", current_row);

        for k in current_row.iter() {
            let connections = map
                .get(k)
                .unwrap()
                .iter()
                .filter(|v| !denylist.contains(v))
                .collect::<Vec<&u32>>();

            if connections.is_empty() {
                continue;
            }
            next_row.push(*connections[0]);
            denylist.push(*connections[0]);
        }

        if next_row.len() == 1 {
            println!("Part 1: {}", next_row[0]);
            break;
        }

        current_row = next_row;
        next_row = vec![];
    }
}
