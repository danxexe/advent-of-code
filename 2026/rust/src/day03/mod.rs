use crate::InputLines;
use std::fmt::{self, Debug};
use std::cmp;
use std::ops::Index;

#[derive(Debug)]
struct MapRow(Vec<bool>);

#[derive(Debug)]
struct ForestMap(Vec<MapRow>);

// region: parse
impl MapRow {
    fn parse(raw: &str) -> MapRow {
        MapRow(raw.chars().map(|c| c == '#').collect())
    }
}

impl ForestMap {
    fn parse(lines: InputLines) -> ForestMap {
        ForestMap(lines.map(|line| MapRow::parse(&line)).collect())
    }
}
// endregion

// region: indexing

impl Index<usize> for MapRow {
    type Output = bool;

    fn index(&self, index: usize) -> &Self::Output {
        &self.0[index]
    }
}

impl Index<usize> for ForestMap {
    type Output = MapRow;

    fn index(&self, index: usize) -> &Self::Output {
        &self.0[index]
    }
}
// endregion

// region: debug
impl fmt::Display for MapRow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for tree in &self.0 {
            write!(f, "{}", if *tree { "#" } else { "." })?
        }
        Ok(())
    }
}

impl fmt::Display for ForestMap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in &self.0 {
            write!(f, "{}\n", row)?
        }
        Ok(())
    }
}
// endregion

pub const INPUT: &str  = concat!("src/day", "03", "/input.txt");

fn solution(lines: InputLines) -> isize {
    let forest = ForestMap::parse(lines);
    let max_box_size_minus1 = cmp::min(forest.0.len(), forest[0].0.len()) - 1;

    let mut count = 0;

    // println!("{}", &forest);

    for (y, row) in forest.0.iter().enumerate() {
        for (x, is_tree) in row.0.iter().enumerate() {
            if !is_tree { continue; }

            let max_possible_inc = cmp::min(max_box_size_minus1 - x, max_box_size_minus1 - y);

            for inc in 1..=max_possible_inc {
                let top_right = row[x + inc];
                let bottom_left = forest[y + inc][x];
                let bottom_right = forest[y + inc][x + inc];

                if top_right && bottom_left && bottom_right {
                    count += 1;
                }
            }
        }
    }

    count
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
fn sample_part1_sample4() {
    assert_eq!(solution_for(concat!("src/day", "03", "/sample4.txt"), &part1), 1);
}

#[test]
fn input_part1() {
    assert_eq!(solution_for(INPUT, &part1), 340);
}

// #[test]
// fn sample_part2() {
//     assert_eq!(solution_for(SAMPLE, &part2), 1337);
// }

// #[test]
// fn input_part2() {
//     assert_eq!(solution_for(INPUT, &part2), 1337);
// }
