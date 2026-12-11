use std::{io::Error, time::Instant};

use crate::solution::{DaySolution, PartSolution};

pub fn run() -> Result<DaySolution, Error> {
    let part1_start = Instant::now();
    const RAW_INPUT: &str = include_str!("../inputs/day03.txt");

    let grid: Vec<Vec<char>> = RAW_INPUT
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    // Turn grid of chars into grid of indices where hashes are
    let indices: Vec<Vec<usize>> = grid
        .iter()
        .map(|row| {
            row.iter()
                .enumerate()
                .filter(|(_, x)| **x == '#')
                .map(|(i, _)| i)
                .collect()
        })
        .collect();

    let mut squares_count = 0;
    for top_row in 0..indices.len() {
        for top_left in 0..(indices[top_row].len() - 1) {
            for top_right in (top_left + 1)..indices[top_row].len() {
                let diff = indices[top_row][top_right] - indices[top_row][top_left];
                if top_row + diff < indices.len() {
                    let bottom_row = &indices[top_row + diff];
                    if bottom_row.contains(&indices[top_row][top_left])
                        && bottom_row.contains(&indices[top_row][top_right])
                    {
                        squares_count += 1;
                    }
                }
            }
        }
    }

    let part1_solution = PartSolution {
        result: squares_count.to_string(),
        duration: part1_start.elapsed(),
    };

    let part2_start = Instant::now();
    let part2_solution = PartSolution {
        result: String::from("NOT IMPLEMENTED"),
        duration: part2_start.elapsed(),
    };

    Ok(DaySolution {
        part1: part1_solution,
        part2: part2_solution,
    })
}
