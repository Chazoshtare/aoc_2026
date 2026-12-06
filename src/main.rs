use std::{fs, path::Path};

use crate::days::{day1, day2, day3, day4, day5, day6};

mod days;
mod grid;
mod graph;

type Solver = fn(&str) -> u32;

fn main() {
    let days: &[(Solver, Solver)] = &[
        (day1::solve_part1, day1::solve_part2),
        (day2::solve_part1, day2::solve_part2),
        (day3::solve_part1, day3::solve_part2),
        (day4::solve_part1, day4::solve_part2),
        (day5::solve_part1, day5::solve_part2),
        (day6::solve_part1, day6::solve_part2),
    ];
    days.iter().enumerate().for_each(|(i, (part1, part2))| {
        let index = i + 1;
        let input = read_input(Path::new(&format!("inputs/day{index}.txt")));
        let solution1 = part1(&input);
        println!("Day {index}, part 1 solution {}", solution1);
        let solution2 = part2(&input);
        println!("Day {index}, part 2 solution {}", solution2);
    });
}

fn read_input(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|_| panic!("couldn't read input file {path:?}"))
}
