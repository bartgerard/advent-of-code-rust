use itertools::Itertools;

const COLORS: &str = "roygbv";

pub fn part_one(input: &str) -> u64 {
    let path: Vec<usize> = parse(input).collect();
    travel(&path)
}

/// From red, the furthest moves are r, v, b, g, y, o. Repeating a color is always
/// the furthest move, so using up each color in that order is the best program.
const FURTHEST_FIRST_STARTING_WITH_R: &str = "rvbgyo"; // "r" + "oygbv" reversed

pub fn part_two(input: &str) -> u64 {
    let rearranged: String = input
        .trim()
        .chars()
        .sorted_by_key(|&c| FURTHEST_FIRST_STARTING_WITH_R.find(c))
        .collect();
    part_one(&rearranged)
}

fn parse(input: &str) -> impl Iterator<Item = usize> {
    "r".chars()
        .chain(input.trim().chars())
        .map(|c| COLORS.find(c).unwrap())
}

fn travel(path: &[usize]) -> u64 {
    path.windows(2).map(|w| distance(w[0], w[1])).sum()
}

fn distance(from: usize, to: usize) -> u64 {
    match (to + COLORS.len() - from) % COLORS.len() {
        0 => COLORS.len() as u64, // same color: go around once
        steps => steps as u64,
    }
}
