use std::cmp::Reverse;
use std::collections::HashMap;
use std::path::Path;
use anyhow::{self, Context};
use xmas::display_result;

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

    let ids_count = parse_id_count(input)?;
    let most_common = {
        let mut vec = ids_count
            .iter()
            .collect::<Vec<_>>();
        vec.sort_by_key(|x| Reverse(x.1));
        vec.iter().map(|x| *x.0).collect::<Vec<_>>()
    };

    let result = most_common
        .iter()
        .take(3)
        .fold(1, |acc, x| acc * x);

    display_result(&result);
    Ok(())
}

fn part_2(input: &str) -> anyhow::Result<()> {
    println!("Part 2:");

    let ids_count = parse_id_count(input)?;
    let least_common = {
        let mut vec = ids_count
            .iter()
            .collect::<Vec<_>>();
        vec.sort_by_key(|x| x.1);
        vec.iter().map(|x| *x.0).collect::<Vec<_>>()
    };

    let result = least_common
        .iter()
        .take(3)
        .fold(1, |acc, x| acc * x);

    display_result(&result);
    Ok(())
}

fn parse_id_count(input: &str) -> anyhow::Result<HashMap<i32, i32>> {
    input
        .lines()
        .try_fold(HashMap::<i32, i32>::new(), |mut count, line| {
            let id = line.parse::<i32>()?;
            *count.entry(id).or_default() += 1;
            anyhow::Ok(count)
        })
}
