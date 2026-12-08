pub mod day1;
pub mod day2;
pub mod day3;
pub mod day4;
pub mod day5;
pub mod day6;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use crate::read_input;

    use super::*;

    #[test]
    fn day1_part1_returns_correct_solution() {
        let input = read_input(Path::new("inputs/day1.txt"));
        let solution = day1::solve_part1(&input);
        assert_eq!(solution, 329571312);
    }

    #[test]
    fn day1_part2_returns_correct_solution() {
        let input = read_input(Path::new("inputs/day1.txt"));
        let solution = day1::solve_part2(&input);
        assert_eq!(solution, 158870400);
    }

    #[test]
    fn day2_part1_returns_correct_solution() {
        let input = read_input(Path::new("inputs/day2.txt"));
        let solution = day2::solve_part1(&input);
        assert_eq!(solution, 3400);
    }

    #[test]
    fn day2_part2_returns_correct_solution() {
        let input = read_input(Path::new("inputs/day2.txt"));
        let solution = day2::solve_part2(&input);
        assert_eq!(solution, 5599);
    }

    #[test]
    fn day3_part1_returns_correct_solution() {
        let input = read_input(Path::new("inputs/day3.txt"));
        let solution = day3::solve_part1(&input);
        assert_eq!(solution, 394);
    }

    #[test]
    fn day3_part2_returns_correct_solution() {
        let input = read_input(Path::new("inputs/day3.txt"));
        let solution = day3::solve_part2(&input);
        assert_eq!(solution, 1968);
    }

    #[test]
    fn day4_part1_returns_correct_solution() {
        let input = read_input(Path::new("inputs/day4.txt"));
        let solution = day4::solve_part1(&input);
        assert_eq!(solution, 8132);
    }

    #[test]
    fn day4_part2_returns_correct_solution() {
        let input = read_input(Path::new("inputs/day4.txt"));
        let solution = day4::solve_part2(&input);
        assert_eq!(solution, 1642);
    }

    #[test]
    fn day5_part1_returns_correct_solution() {
        let input = read_input(Path::new("inputs/day5.txt"));
        let solution = day5::solve_part1(&input);
        assert_eq!(solution, 23815);
    }

    #[test]
    fn day5_part2_returns_correct_solution() {
        let input = read_input(Path::new("inputs/day5.txt"));
        let solution = day5::solve_part2(&input);
        assert_eq!(solution, 38437889);
    }

    #[test]
    fn day6_part1_returns_correct_solution() {
        let input = read_input(Path::new("inputs/day6.txt"));
        let solution = day6::solve_part1(&input);
        assert_eq!(solution, 770);
    }

    #[test]
    fn day6_part2_returns_correct_solution() {
        let input = read_input(Path::new("inputs/day6.txt"));
        let solution = day6::solve_part2(&input);
        assert_eq!(solution, "45,53");
    }
}
