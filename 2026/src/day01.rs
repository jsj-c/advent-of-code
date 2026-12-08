use std::{collections::BTreeMap, io::Error};

pub fn run() -> Result<(String, String), Error> {
    let inputs: Vec<i64> = include_str!("../inputs/day01.txt")
        .lines()
        .map(|line| line.parse::<i64>().unwrap())
        .collect();

    let mut frequency_map = BTreeMap::new();
    for num in inputs {
        frequency_map
            .entry(num)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let mut frequency_vec = Vec::from_iter(frequency_map);
    frequency_vec.sort_by(|&(_, a), &(_, b)| b.cmp(&a));

    let result_part1 = frequency_vec[0].0 * frequency_vec[1].0 * frequency_vec[2].0;

    frequency_vec.reverse();
    let result_part2 = frequency_vec[0].0 * frequency_vec[1].0 * frequency_vec[2].0;

    Ok((result_part1.to_string(), result_part2.to_string()))
}
