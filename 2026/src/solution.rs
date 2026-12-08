use std::time::Duration;

pub struct DaySolution {
    pub part1: PartSolution,
    pub part2: PartSolution,
}

pub struct PartSolution {
    pub result: String,
    pub duration: Duration,
}
