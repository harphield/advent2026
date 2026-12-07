use itertools::Itertools;
use regex::Regex;
use std::fs::File;
use std::io::{self, BufRead};
use std::vec;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = File::open("input.txt")?;

    let re = Regex::new(r"\[([a-z0-9*\/\->]+)\]").unwrap();

    for line in io::BufReader::new(file).lines() {
        let mut result = 0;
        let line = line.unwrap();

        let mut buttons = vec![];
        for r in re
            .captures_iter(line.as_str())
            .map(|c| c.get(1).unwrap().as_str())
        {
            buttons.push(r);
        }

        println!("{:#?}", buttons);

        let mut count = 1;
        let mut counted = vec![];

        loop {
            println!("count {}", count);
            for combination in itertools::repeat_n(&buttons, count).multi_cartesian_product() {
                let mut value = 0;

                println!("{:#?}", combination);

                for c in combination.iter() {
                    value = handle_command(c, value);
                }

                if counted.contains(&value) {
                    continue;
                }

                println!("value: {}", value);

                counted.push(value);
                result += value;
            }

            count += 1;
            if count > 3 {
                break;
            }
        }

        println!("Part 1: {:#?}", result);
    }

    Ok(())
}

fn handle_command(command: &str, mut value: u32) -> u32 {
    // [*A]
    // When pressed, multiplies the displayed value by A. If the screen currently shows 0, pushing [*11]
    // once would leave the value as 0; if the screen currently shows 123, pushing [*11] would change
    // the value to 1353.

    if command.starts_with('*') {
        let mul = command.strip_prefix('*').unwrap().parse::<u32>().unwrap();
        value *= mul;
        return value;
    }

    // [/A]
    // When pressed, divides the displayed value by A, rounded down. If the screen currently shows 118,
    // pushing [/7] would change the value to 16; pushing [/7] again would change the value to 2.

    if command.starts_with('/') {
        let div = command.strip_prefix('/').unwrap().parse::<u32>().unwrap();
        value /= div;
        return value;
    }

    // [oct]
    // When pressed, replaces the displayed value with the digits of its octal representation.
    // If the screen currently shows 123, pushing [oct] would change the value to 173; pushing [oct]
    // a second time would change the value to 255.

    if command == "oct" {
        value = format!("{:o}", value).parse::<u32>().unwrap();
        return value;
    }

    // [bksp]
    // When pressed, removes the rightmost digit of the displayed value. (If the displayed value only
    // had one digit, the value becomes 0 instead.) If the screen currently shows 26, pushing [bksp]
    // would change the value to 2; pushing [bksp] a second time would change the value to 0, and
    // pushing [bksp] again would leave the value as 0.

    if command == "bksp" {
        value /= 10;
        return value;
    }

    value = match command.parse::<u32>() {
        Ok(n) => {
            // [A]
            // appends A to the displayed value. (If the displayed value was 0, it is replaced with A instead.)
            // So, if the screen currently shows 0, pushing [3] once would change the value to 3, and pushing
            // it a second time would change the value to 33.

            if value == 0 {
                value = n;
            } else {
                value = value * 10 + n;
            }

            value
        }
        Err(_) => {
            // [A->B]
            // When pressed, replaces all instances of A in the displayed value with B. If the screen
            // currently shows 101, pushing [1->8] would change the value to 808. If the screen currently
            // shows 0, pushing [0->8] would change the value to 8.

            let ab = command.split("->").collect::<Vec<&str>>();

            let s = value.to_string();
            let v = s.replace(ab[0], ab[1]).parse::<u32>().unwrap();

            value = v;
            value
        }
    };

    value
}
