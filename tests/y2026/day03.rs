use crate::common::load;
use advent_of_code_rust::y2026::day03::{part_one, part_two};
use rstest::rstest;

// Small examples can stay inline; delete this and its cases when using example files only.
const EXAMPLE: &str = "";

#[rstest]
#[case::example(EXAMPLE, 0)]
#[case::example_1(&load("2026/day03_example_1.txt"), 0)]
#[case::input(&load("2026/day03_input.txt"), 0)]
fn part_one_cases(#[case] input: &str, #[case] expected: u64) {
    assert_eq!(part_one(input), expected);
}

#[rstest]
#[case::example(EXAMPLE, 0)]
#[case::example_1(&load("2026/day03_example_1.txt"), 0)]
#[case::input(&load("2026/day03_input.txt"), 0)]
fn part_two_cases(#[case] input: &str, #[case] expected: u64) {
    assert_eq!(part_two(input), expected);
}
