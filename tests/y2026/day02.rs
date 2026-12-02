use crate::common::load;
use advent_of_code_rust::y2026::day02::{part_one, part_two};
use rstest::rstest;

#[rstest]
#[case::obbvb("obbvb", 16)]
#[case::roygbv("roygbv", 11)]
#[case::vbgyor("vbgyor", 30)]
#[case::vvvvvv("vvvvvv", 35)]
#[case::input(&load("2026/day02_input.txt"), 3411)]
fn part_one_cases(#[case] input: &str, #[case] expected: u64) {
    assert_eq!(part_one(input), expected);
}

#[rstest]
#[case::rybryb("rybryb", 32)]
#[case::vrvbvg("vrvbvg", 33)]
#[case::groovyyoyo("groovyyoyo", 55)]
#[case::roygbv_x3("roygbvroygbvroygbv", 103)]
#[case::input(&load("2026/day02_input.txt"), 5623)]
fn part_two_cases(#[case] input: &str, #[case] expected: u64) {
    assert_eq!(part_two(input), expected);
}
