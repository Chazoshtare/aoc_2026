use crate::grid::{Coordinates, Direction, Distance, Grid};

const TREE: char = '#';

pub fn solve_part1(input: &str) -> u32 {
    let grid = parse_input(input);
    let trees = grid.all_occurrences_of(&TREE);
    let mut count = 0;
    for upper_left_tree in trees {
        let diagonals =
            grid.all_occurrences_of_in_direction(&upper_left_tree, &Direction::SouthEast, &TREE);
        for diagonal in diagonals {
            let upper_right = Coordinates::new(upper_left_tree.row, diagonal.column);
            let lower_left = Coordinates::new(diagonal.row, upper_left_tree.column);
            if grid.element_at(&upper_right) == Some(&TREE)
                && grid.element_at(&lower_left) == Some(&TREE)
            {
                count += 1;
            }
        }
    }
    count
}

pub fn solve_part2(input: &str) -> u32 {
    let grid = parse_input(input);
    let mut trees = grid.all_occurrences_of(&TREE);
    let mut count = 0;
    while !trees.is_empty() {
        let current = trees.remove(0);
        let mut moving = current.clone();
        trees
            .iter()
            .filter(|tree| tree.column > current.column)
            .for_each(|corner| {
                let mut distance = Distance::between(&current, corner);
                let mut seen = vec![];
                for _ in 0..4 {
                    moving.move_by(&distance);
                    seen.push(moving.clone());
                    distance = distance.rotated_clockwise_ninety_degrees();
                }
                if seen
                    .iter()
                    .all(|coordinates| grid.element_at(coordinates) == Some(&TREE))
                    && moving == current
                {
                    count += 1;
                }
            });
    }
    count
}

fn parse_input(input: &str) -> Grid<char> {
    let chars: Vec<_> = input.lines().map(|line| line.chars().collect()).collect();
    Grid::new(chars)
}
