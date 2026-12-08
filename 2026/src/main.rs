use std::env;
use std::io::Error;

mod day01;
mod day02;

fn main() -> Result<(), Error> {
    let args: Vec<String> = env::args().collect();

    let day: u32 = args
        .get(1)
        .expect("Usage: cargo run -- <day>")
        .parse()
        .expect("Day must be a number");

    let day_result = match day {
        1 => day01::run(),
        2 => day02::run(),
        _ => panic!("Day {} is not implemented", day),
    }
    .unwrap();

    println!("Part 1 result = {}", day_result.0);
    println!("Part 2 result = {}", day_result.1);

    Ok(())
}
