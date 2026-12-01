mod day01;

use std::fs::File;
use std::io::{BufRead, BufReader};
use anyhow::Result;

pub fn read_lines(filename: &str) -> Result<impl Iterator<Item = String>> {
    let input = File::open(filename)?;
    let reader = BufReader::new(input);
    let lines = reader.lines().into_iter().map(|line| line.unwrap());

    Ok(lines)
}

fn main() -> Result<()> {
    println!("run with `cargo test`");

    Ok(())
}
