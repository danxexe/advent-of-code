use crate::InputLines;
use std::collections::HashMap;

pub const SAMPLE: &str = concat!("src/day", "01", "/sample.txt");
pub const INPUT: &str  = concat!("src/day", "01", "/input.txt");

fn solution(lines: InputLines, sort_direction: i32) -> i32 {

    let mut count_by_id = HashMap::new();

    for l in lines {
        let id = l.trim().parse::<i32>().expect("should be int");
        count_by_id.entry(id).and_modify(|v| { *v += 1 }).or_insert(1);
    }

    let mut sorted: Vec<_> = count_by_id.iter().collect();
    sorted.sort_by_key(|kv| kv.1 * sort_direction);

    let top3: Vec<_> = sorted.iter().take(3).map(|kv| { kv.0 }).collect();
    let result = top3.iter().fold(1, |acc, v| acc * (*v));

    result
}

pub fn part1(lines: InputLines) -> i32 {
    solution(lines, -1)
}

pub fn part2(lines: InputLines) -> i32 {
    solution(lines, 1)
}

#[cfg(test)]
use crate::solution_for;

#[test]
fn sample_part1() {
    assert_eq!(solution_for(SAMPLE, &part1), 186276);
}

#[test]
fn input_part1() {
    assert_eq!(solution_for(INPUT, &part1), 65837772);
}

#[test]
fn sample_part2() {
    assert_eq!(solution_for(SAMPLE, &part2), 193050);
}

#[test]
fn input_part2() {
    assert_eq!(solution_for(INPUT, &part2), 49776384);
}
