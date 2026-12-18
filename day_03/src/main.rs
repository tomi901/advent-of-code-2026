use std::path::Path;
use std::str::FromStr;
use anyhow::{self, Context};
use day_03::{count_squares, count_squares_rotated};
use xmas::display_result;
use xmas::map2d::ByteMap;

fn main() -> anyhow::Result<()> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("input.txt");
    let input = std::fs::read_to_string(path)
        .context("Error reading input file.")?;

    part_1(&input)?;
    println!();
    part_2(&input)?;
    Ok(())
}

fn part_1(input: &str) -> anyhow::Result<()> {
    println!("Part 1:");
    
    let forest = ByteMap::from_str(input)?;
    let result = count_squares(&forest);

    display_result(&result);
    Ok(())
}

fn part_2(input: &str) -> anyhow::Result<()> {
    println!("Part 2:");
    let forest = ByteMap::from_str(input)?;
    // Part 2 works, but the example (196 squares) doesn't??
    let result = count_squares_rotated(&forest);

    display_result(&result);
    Ok(())
}
