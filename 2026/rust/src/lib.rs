pub mod day01;
pub mod day02;

use std::fs::File;
use std::io::{BufRead, BufReader};

pub type InputLines = Box<dyn Iterator<Item = String>>;

pub fn read_lines(filename: &str) -> InputLines {
    let input = File::open(filename).expect("failed to read file");
    let reader = BufReader::new(input);
    let lines = reader.lines().into_iter().map(|line| line.expect("failed to read line"));

    Box::new(lines)
}

pub fn solution_for<T>(input: &str, compute: impl Fn(InputLines) -> T) -> T {
    let lines = read_lines(input);
    compute(lines)
}
