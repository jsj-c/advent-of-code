use std::{io::Error, time::Instant};

use crate::solution::{DaySolution, PartSolution};

pub fn run() -> Result<DaySolution, Error> {
    let part1_start = Instant::now();
    const RAW_INPUT: &str = include_str!("../inputs/day03.txt");

    let grid: Vec<Vec<char>> = RAW_INPUT
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    // Assuming a square grid here
    let grid_dimensions = grid.len();

    let mut squares_count = 0;
    for row_idx in 0..grid_dimensions {
        for square_size in 1..grid_dimensions - row_idx {
            for col_idx in 0..grid_dimensions - square_size {
                if grid[row_idx][col_idx] == '#'
                    && grid[row_idx][col_idx + square_size] == '#'
                    && grid[row_idx + square_size][col_idx] == '#'
                    && grid[row_idx + square_size][col_idx + square_size] == '#'
                {
                    squares_count += 1;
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
