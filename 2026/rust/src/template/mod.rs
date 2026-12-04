use crate::InputLines;

pub const SAMPLE: &str = concat!("src/day", "X", "/sample.txt");
pub const INPUT: &str  = concat!("src/day", "X", "/input.txt");

fn solution(lines: InputLines) -> isize {
    let _ = lines;
    todo!()
}

pub fn part1(lines: InputLines) -> isize {
    solution(lines)
}

pub fn part2(lines: InputLines) -> isize {
    solution(lines)
}

#[cfg(test)]
use crate::solution_for;

#[test]
fn sample_part1() {
    assert_eq!(solution_for(SAMPLE, &part1), 1337);
}

// #[test]
// fn input_part1() {
//     assert_eq!(solution_for(INPUT, &part1), 1337);
// }

// #[test]
// fn sample_part2() {
//     assert_eq!(solution_for(SAMPLE, &part2), 1337);
// }

// #[test]
// fn input_part2() {
//     assert_eq!(solution_for(INPUT, &part2), 1337);
// }
