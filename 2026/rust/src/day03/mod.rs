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

impl ForestMap {
    fn is_tree(&self, xy: (usize, usize)) -> bool {
        if let Some(row) = self.0.get(xy.1) && let Some(found) = row.0.get(xy.0) {
            return *found;
        }

        false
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

fn solution(lines: InputLines, rotate: bool) -> isize {
    let forest = ForestMap::parse(lines);
    let max_box_size_minus1 = cmp::min(forest.0.len(), forest[0].0.len()) - 1;

    let mut count = 0;

    // println!("{}", &forest);

    for (y, row) in forest.0.iter().enumerate() {
        for (x, is_tree) in row.0.iter().enumerate() {
            if !is_tree { continue; }

            let max_possible_inc = cmp::min(max_box_size_minus1 - x, max_box_size_minus1 - y);

            for inc in 1..=max_possible_inc {
                let corners = aligned_indices((x, y), inc);

                if all_trees(&forest, corners) {
                    count += 1;
                }
            }

            if rotate {
                for inc in 1..=max_box_size_minus1 {
                    let corners = aligned_indices((x, y), inc);
                    for rot in 1..inc {
                        if let Some(corners) = rotated_corners(corners, rot.try_into().unwrap()) {
                            if all_trees(&forest, corners) {
                                count += 1;
                            }

                        }
                    }
                }
            }

        }
    }

    count
}

type Vec2d = (usize, usize);
type OtherCorners = (Vec2d, Vec2d, Vec2d);

fn aligned_indices((x, y): Vec2d, inc: usize) -> OtherCorners {
    (
        (x + inc, y), // top rigth
        (x, y + inc), // bottom left
        (x + inc, y + inc), // bottom right
    )
}

fn rotated((x, y): Vec2d, rotx: isize, roty: isize) -> Option<Vec2d> {
    let ix: isize = x.try_into().expect("overflow");
    let iy: isize = y.try_into().expect("overflow");

    let new_x = ix + rotx;
    let new_y = iy + roty;

    if new_x >= 0 && new_y >= 0 {
        Some((new_x.try_into().unwrap(), new_y.try_into().unwrap()))
    } else {
        None
    }
}

fn rotated_corners(corners: OtherCorners, rot: isize) -> Option<OtherCorners> {
    if let (Some(a), Some(b), Some(c)) =
    (rotated(corners.0, -rot, rot), rotated(corners.1, -rot, -rot), rotated(corners.2, -(rot * 2), 0)) {
        Some((a, b, c))
    } else {
        None
    }
}

fn all_trees(forest: &ForestMap, (a, b, c): OtherCorners) -> bool {
    forest.is_tree(a) && forest.is_tree(b) && forest.is_tree(c)
}

pub fn part1(lines: InputLines) -> isize {
    solution(lines, false)
}

pub fn part2(lines: InputLines) -> isize {
    solution(lines, true)
}

#[cfg(test)]
use crate::solution_for;

#[test]
fn sample_part1_sample1() {
    assert_eq!(solution_for("src/day03/sample1.txt", &part1), 1);
}

#[test]
fn input_part1() {
    assert_eq!(solution_for(INPUT, &part1), 340);
}

#[test]
fn sample_part2_sample2() {
    assert_eq!(solution_for("src/day03/sample2.txt", &part2), 1);
}

#[test]
fn sample_part2_sample3() {
    assert_eq!(solution_for("src/day03/sample3.txt", &part2), 1);
}

#[test]
fn sample_part2_sample4() {
    assert_eq!(solution_for("src/day03/sample4.txt", &part2), 1);
}

#[test]
fn sample_part2_sample5() {
    assert_eq!(solution_for("src/day03/sample5.txt", &part2), 196);
}

#[test]
fn input_part2() {
    assert_eq!(solution_for(INPUT, &part2), 1353);
}
