use std::collections::HashMap;

use itertools::Itertools;

pub fn part_one(input: &str) -> u64 {
    by_frequency(parse(input).counts()).rev().take(3).product()
}

pub fn part_two(input: &str) -> u64 {
    by_frequency(parse(input).counts()).take(3).product()
}

fn parse(input: &str) -> impl Iterator<Item = u64> {
    input.lines().map(|line| line.trim().parse().unwrap())
}

/// Ids from least to most frequent.
fn by_frequency(counts: HashMap<u64, usize>) -> impl DoubleEndedIterator<Item = u64> {
    // sorted_unstable_by_key (itertools) vs sort_unstable_by_key (vanilla)
    //
    //     let mut pairs: Vec<_> = counts.into_iter().collect();
    //     pairs.sort_unstable_by_key(|&(id, count)| (count, id));
    //     pairs.into_iter().map(|(id, _)| id)
    counts
        .into_iter()
        .sorted_unstable_by_key(|&(id, count)| (count, id))
        .map(|(id, _)| id)
}
