use std::env;
use std::io::Error;
use std::time::Instant;

mod day01;
mod day02;
mod day03;
mod solution;

fn main() -> Result<(), Error> {
    let args: Vec<String> = env::args().collect();

    let days_to_run: Vec<u32> = {
        let day_arg = args.get(1).expect("Usage: cargo run -- <day/all>");
        let mut day_vec = Vec::new();
        if day_arg == "all" {
            day_vec.push(1);
            day_vec.push(2);
            day_vec.push(3);
        } else {
            let day: u32 = day_arg.parse().expect("Day must be a number or 'all'");
            day_vec.push(day);
        }
        day_vec
    };

    let total_start = Instant::now();
    for day in &days_to_run {
        let solution = match day {
            1 => day01::run(),
            2 => day02::run(),
            3 => day03::run(),
            _ => panic!("Day {} is not implemented", day),
        }
        .unwrap();

        println!(
            "Day {} Part 1 finished (in {:?}):\t{}",
            day, &solution.part1.duration, &solution.part1.result
        );
        println!(
            "Day {} Part 2 finished (in {:?}):\t{}",
            day, &solution.part2.duration, &solution.part2.result
        );
    }
    if days_to_run.len() > 1 {
        let total_elapsed = total_start.elapsed();
        println!("Total runtime: {:?}", total_elapsed);
    }
    Ok(())
}
