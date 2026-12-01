use std::collections::HashMap;

#[allow(unused)]
pub fn part1<I>(lines: I) -> i32
where I: IntoIterator, I::Item: AsRef<str> {

    let mut count_by_id = HashMap::new();

    for l in lines {
        let id = l.as_ref().trim().parse::<i32>().unwrap();
        count_by_id.entry(id).and_modify(|v| { *v += 1 }).or_insert(1);
    }

    let mut sorted: Vec<_> = count_by_id.iter().collect();
    sorted.sort_by_key(|kv| -kv.1);

    let top3: Vec<_> = sorted.iter().take(3).map(|kv| { kv.0 }).collect();

    let result = top3.iter().fold(1, |acc, v| acc * (*v));

    result
}

#[test]
fn part1_sample() {
    let lines = crate::read_lines("src/day01/sample.txt").expect("failed to read sample file");
    assert_eq!(part1(lines), 186276);
}

#[test]
fn part1_input() {
    let lines = crate::read_lines("src/day01/input.txt").expect("failed to read input file");
    assert_eq!(part1(lines), 65837772);
}
