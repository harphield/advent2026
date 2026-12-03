use std::fs::File;
use std::io::{self, BufRead};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = File::open("input.txt")?;

    let mut width = 0;
    let mut height = 0;
    let mut grid = Vec::new();

    for line in io::BufReader::new(file).lines() {
        let line = line.unwrap();

        grid.extend(line.chars());

        if width == 0 {
            width = line.len();
        }

        height += 1;
    }

    let mut result = 0;

    for (i, c) in grid.iter().enumerate() {
        if c == &'#' {
            result += find_square(i, 1, width, height, &grid);
        }
    }

    println!("Part 1: {:#?}", result);

    result = 0;
    for (i, c) in grid.iter().enumerate() {
        if c == &'#' {
            result += find_square_with_shift(i, 1, width, &grid);
        }
    }

    println!("Part 2: {:#?}", result);

    Ok(())
}

fn find_square(
    index: usize,
    square_size: usize,
    width: usize,
    height: usize,
    grid: &[char],
) -> u32 {
    let x = index % width;
    let y = index / width;

    let mut count = 0;

    if x + square_size >= width || y + square_size >= height {
        return count;
    }

    if get_grid_value(x + square_size, y, width, grid) == '#'
        && get_grid_value(x, y + square_size, width, grid) == '#'
        && get_grid_value(x + square_size, y + square_size, width, grid) == '#'
    {
        count += 1;
    }

    count += find_square(index, square_size + 1, width, height, grid);

    count
}

fn find_square_with_shift(index: usize, square_size: usize, width: usize, grid: &[char]) -> u32 {
    let x = index % width;
    let y = index / width;

    let mut count = 0;

    for shift in 0..square_size {
        if x + square_size - shift >= width
            || x < shift
            || y + square_size - shift >= width
            || y + square_size >= width
        {
            continue;
        }

        // A --- B
        // |     |
        // |     |
        // C --- D

        // A is my source (x, y)
        // B:
        let b_x = x + square_size - shift;
        let b_y = y + shift;

        // C:
        let c_x = x - shift;
        let c_y = y + square_size - shift;

        // D:
        let d_x = x + square_size - (shift * 2);
        let d_y = y + square_size;

        if get_grid_value(b_x, b_y, width, grid) == '#'
            && get_grid_value(c_x, c_y, width, grid) == '#'
            && get_grid_value(d_x, d_y, width, grid) == '#'
        {
            count += 1;
        }
    }

    if square_size < width - 1 {
        count += find_square_with_shift(index, square_size + 1, width, grid);
    }

    count
}

fn get_grid_value(x: usize, y: usize, width: usize, grid: &[char]) -> char {
    *grid.get(y * width + x).unwrap()
}
