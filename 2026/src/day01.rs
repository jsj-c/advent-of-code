use crate::solution::{DaySolution, PartSolution};
use std::{collections::BTreeMap, io::Error, time::Instant};

pub fn run() -> Result<DaySolution, Error> {
    let part1_start = Instant::now();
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
    let part1_solution = PartSolution {
        result: result_part1.to_string(),
        duration: part1_start.elapsed(),
    };

    let part2_start = Instant::now();
    frequency_vec.reverse();
    let result_part2 = frequency_vec[0].0 * frequency_vec[1].0 * frequency_vec[2].0;
    let part2_solution = PartSolution {
        result: result_part2.to_string(),
        duration: part2_start.elapsed(),
    };

    Ok(DaySolution {
        part1: part1_solution,
        part2: part2_solution,
    })
}
