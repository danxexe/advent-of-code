use crate::InputLines;
use std::fmt::{self, Debug};

pub const SAMPLE: &str = concat!("src/day", "02", "/sample.txt");
pub const INPUT: &str  = concat!("src/day", "02", "/input.txt");

#[derive(Debug, PartialEq, Clone)]
struct Waypoint(char);

impl fmt::Display for Waypoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone)]
struct WaypointSequence(Vec<Waypoint>);

impl WaypointSequence {
    fn parse(raw: &str) -> WaypointSequence {
        WaypointSequence(raw.chars().map(|c| Waypoint(c)).collect())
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

fn solution(lines: InputLines, optimize: bool) -> usize {
    let raw_program = lines.take(1).next().expect("should contain program");
    let mut program = WaypointSequence::parse(&raw_program);

    let mut waypoints = generate_waypoints();
    let _ = waypoints.by_ref().next(); // force moving from current position allow take_while check

    let mut steps = 0;

    if optimize {
        program = optimize_program(program);
    }

    for instruction in program.0 {
        let path = WaypointSequence(waypoints.by_ref().take_while(|current| current != &instruction).collect());
        let count = path.0.len() + 1; // count including forced move

        steps += count;
    }

    steps
}

fn generate_waypoints() -> impl Iterator<Item = Waypoint> {
    "roygbv".chars().map(|c| Waypoint(c)).cycle()
}

const OPTIMAL_ORDER: &str = "rvbgyo";

fn optimize_program(program: WaypointSequence) -> WaypointSequence {
    let mut sorted: Vec<_> = program.0.iter().map(|w| w.0).collect();
    sorted.sort_by_key(|w| OPTIMAL_ORDER.find(*w));
    let optimized: Vec<Waypoint> = sorted.iter().map(|c| Waypoint(*c)).collect();

    WaypointSequence(optimized)
}

pub fn part1(lines: InputLines) -> usize {
    solution(lines, false)
}

pub fn part2(lines: InputLines) -> usize {
    solution(lines, true)
}

#[cfg(test)]
use crate::{solution_for, to_lines};

#[test]
fn sample_part1() {
    assert_eq!(solution_for(SAMPLE, &part1), 16);
}

#[test]
fn input_part1() {
    assert_eq!(solution_for(INPUT, &part1), 3337);
}

#[test]
fn sample_part2_sample1() {
    assert_eq!(solution(to_lines(vec!["rybryb"]), true), 32);
}

#[test]
fn sample_part2_sample2() {
    assert_eq!(solution(to_lines(vec!["groovyyoyo"]), true), 55);
}

#[test]
fn sample_part2_sample3() {
    assert_eq!(solution(to_lines(vec!["roygbvroygbvroygbv"]), true), 103);
}

#[test]
fn input_part2() {
    assert_eq!(solution_for(INPUT, &part2), 5539);
}
