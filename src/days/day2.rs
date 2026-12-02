use std::collections::HashMap;

pub fn solve_part1(input: &str) -> u32 {
    let targets = parse_input(input);
    let mut ring = ColorRing::new();
    targets.iter().for_each(|target| {
        ring.move_to(*target);
    });
    ring.distance()
}

pub fn solve_part2(input: &str) -> u32 {
    let mut targets = parse_input(input);
    let color_scores: HashMap<char, u32> =
        HashMap::from([('r', 6), ('v', 5), ('b', 4), ('g', 3), ('y', 2), ('o', 1)]);
    targets.sort_by(|a, b| color_scores[b].cmp(&color_scores[a]));
    let mut ring = ColorRing::new();
    targets.iter().for_each(|target| {
        ring.move_to(*target);
    });
    ring.distance()
}

fn parse_input(input: &str) -> Vec<char> {
    input.chars().filter(|c| *c != '\n').collect()
}

struct ColorRing {
    current: char,
    distance: u32,
}

impl ColorRing {
    const SEQUENCE: [char; 12] = ['r', 'o', 'y', 'g', 'b', 'v', 'r', 'o', 'y', 'g', 'b', 'v'];

    fn new() -> Self {
        Self {
            current: 'r',
            distance: 0,
        }
    }

    fn move_to(&mut self, target: char) {
        let mut counter = 0;
        let _ = Self::SEQUENCE
            .iter()
            .skip_while(|now| **now != self.current)
            .skip(1)
            .skip_while(|now| {
                counter += 1;
                **now != target
            })
            .count();
        self.distance += counter;
        self.current = target;
    }

    fn distance(&self) -> u32 {
        self.distance
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_travels_six_steps_to_same_character() {
        let mut ring = ColorRing::new();
        ring.move_to('r');
        assert_eq!(ring.distance(), 6);
    }

    #[test]
    fn two_moves_give_sum_of_distances() {
        let mut ring = ColorRing::new();
        ring.move_to('y');
        ring.move_to('o');
        assert_eq!(ring.distance(), 7);
    }
}
