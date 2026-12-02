use std::fmt::{self, Debug};

use crate::InputLines;

pub const SAMPLE: &str = concat!("src/day", "02", "/sample.txt");
pub const INPUT: &str  = concat!("src/day", "02", "/input.txt");

#[derive(Debug, PartialEq)]
struct Waypoint(char);

#[derive(Debug)]
struct WaypointSequence(Vec<Waypoint>);

impl fmt::Display for Waypoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl fmt::Display for WaypointSequence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (_, waypoint) in self.0.iter().enumerate() {
            write!(f, "{}", waypoint)?
        }
        Ok(())
    }
}

fn solution(lines: InputLines) -> usize {
    let raw_program = lines.take(1).next().expect("should contain program");
    let instructions = raw_program.chars().map(|c| Waypoint(c)).collect();
    let program = WaypointSequence(instructions);

    travel(generate_waypoints(), program)
}

fn generate_waypoints() -> impl Iterator<Item = Waypoint> {
    "roygbv".chars().map(|c| Waypoint(c)).cycle()
}

fn travel(mut waypoints: impl Iterator<Item = Waypoint>, program: WaypointSequence) -> usize {
    // force moving from current position allow take_while check
    let _ = waypoints.by_ref().next();

    let mut steps = 0;

    for instruction in program.0 {
        let path = WaypointSequence(waypoints.by_ref().take_while(|current| current != &instruction).collect());
        let count = path.0.len() + 1; // count including forced move
        
        steps += count;
    }

    steps
}

pub fn part1(lines: InputLines) -> usize {
    solution(lines)
}

pub fn part2(lines: InputLines) -> usize {
    solution(lines)
}

#[cfg(test)]
use crate::solution_for;

#[test]
fn sample_part1() {
    assert_eq!(solution_for(SAMPLE, &part1), 16);
}

#[test]
fn input_part1() {
    assert_eq!(solution_for(INPUT, &part1), 3337);
}

// #[test]
// fn sample_part2() {
//     assert_eq!(solution_for(SAMPLE, &part2), 1337);
// }

// #[test]
// fn input_part2() {
//     assert_eq!(solution_for(INPUT, &part2), 1337);
// }
