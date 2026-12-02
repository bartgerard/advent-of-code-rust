use crate::common::load;
use advent_of_code_rust::y2026::day01::{part_one, part_two};
use rstest::rstest;

#[rstest]
#[case::example_1(&load("2026/day01_example_1.txt"), 186276)]
#[case::input(&load("2026/day01_input.txt"), 118738980)]
fn part_one_cases(#[case] input: &str, #[case] expected: u64) {
    assert_eq!(part_one(input), expected);
}

#[rstest]
#[case::example_1(&load("2026/day01_example_1.txt"), 193050)]
#[case::input(&load("2026/day01_input.txt"), 151461720)]
fn part_two_cases(#[case] input: &str, #[case] expected: u64) {
    assert_eq!(part_two(input), expected);
}
