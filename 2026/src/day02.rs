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
    let starting_point = WAYPOINTS.chars().nth(0).unwrap();

    // Define vector of chars that includes starting point as first element
    let waypoints_str: String = starting_point.to_string() + RAW_INPUT.trim();
    let waypoints: Vec<char> = waypoints_str.chars().collect();

    let total_distance: usize = waypoints
        .windows(2)
        .map(|pair| get_distance(pair[0], pair[1]))
        .sum();

    println!("====== Part 1");
    println!("Total distance: {}", total_distance);

    // Array of counts per possible waypoint e.g. [r, o ,y, g, b, v]
    let mut frequencies: [usize; WAYPOINTS_SIZE] = [0; WAYPOINTS_SIZE];

    let possible_waypoints: Vec<char> = WAYPOINTS.chars().collect();
    for (i, point) in possible_waypoints.iter().enumerate() {
        frequencies[i] = waypoints[1..].iter().filter(|&c| c == point).count();
    }

    // Each appearance of our starting waypoint gives us an entire loop jump
    let mut longest_distance: usize = frequencies[0] * WAYPOINTS_SIZE;

    // Each other character gives us an initial jump and then count - 1 entire loop jumps
    let mut carry = 0;
    for count in &frequencies[1..] {
        if *count == 0 {
            carry += 1;
            continue;
        }

        longest_distance += WAYPOINTS_SIZE - 1 - carry + (count - 1) * WAYPOINTS_SIZE;
        carry = 0
    }

    println!("====== Part 2");
    println!("Longest distance: {}", longest_distance);

    Ok(())
}
