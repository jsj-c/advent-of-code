use std::io::Error;

const WAYPOINTS: &str = "roygbv";
const WAYPOINTS_SIZE: usize = WAYPOINTS.len();

fn get_distance(start: char, dest: char) -> usize {
    if start == dest {
        return WAYPOINTS_SIZE;
    }

    let start_idx = WAYPOINTS
        .find(start)
        .expect(&format!("Starting char '{}' not in WAYPOINTS", start));

    let dest_idx = WAYPOINTS
        .find(dest)
        .expect(&format!("Destination char '{}' not in WAYPOINTS", dest));

    let distance = (dest_idx + WAYPOINTS_SIZE - start_idx) % WAYPOINTS_SIZE;

    distance
}

pub fn run() -> Result<(), Error> {
    const RAW_INPUT: &str = include_str!("../inputs/day02.txt");

    // Define string with
    let waypoints_str: String = WAYPOINTS.chars().nth(0).unwrap().to_string() + RAW_INPUT.trim();
    let waypoints: Vec<char> = waypoints_str.chars().collect();

    let total_distance: usize = waypoints
        .windows(2)
        .map(|pair| get_distance(pair[0], pair[1]))
        .sum();

    println!("Total distance: {}", total_distance);

    Ok(())
}
