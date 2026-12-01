use std::collections::HashMap;

use rayon::iter::{ParallelBridge, ParallelIterator};

pub fn part_one(input: &str) -> Option<u32> {
    let lines = input.lines();

    let mut counts: Vec<_> = lines
        .par_bridge()
        .fold(HashMap::new, |mut acc: HashMap<&str, usize>, line| {
            *acc.entry(line).or_default() += 1;
            acc
        })
        .reduce(HashMap::new, |mut acc, map| {
            for (key, value) in map {
                *acc.entry(key).or_default() += value;
            }
            acc
        })
        .into_iter()
        .collect();

    counts.sort_unstable_by_key(|v| v.1);
    counts.reverse();
    counts.truncate(3);
    let result = counts
        .iter()
        .map(|(k, _)| k)
        .map(|k| k.parse::<u32>().unwrap())
        .product();

    Some(result)
}

pub fn part_two(input: &str) -> Option<u32> {
    let lines = input.lines();

    let mut counts: Vec<_> = lines
        .par_bridge()
        .fold(HashMap::new, |mut acc: HashMap<&str, usize>, line| {
            *acc.entry(line).or_default() += 1;
            acc
        })
        .reduce(HashMap::new, |mut acc, map| {
            for (key, value) in map {
                *acc.entry(key).or_default() += value;
            }
            acc
        })
        .into_iter()
        .collect();

    counts.sort_unstable_by_key(|v| v.1);
    counts.truncate(3);
    let result = counts
        .iter()
        .map(|(k, _)| k)
        .map(|k| k.parse::<u32>().unwrap())
        .product();

    Some(result)
}

adventofcode::advent_of_code!(2026, 1, Some(186276), Some(193050));
