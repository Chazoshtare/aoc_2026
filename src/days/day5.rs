use std::{collections::HashMap, iter};

use itertools::Itertools;

pub fn solve_part1(input: &str) -> u32 {
    let operations = parse_input(input);
    let combinations: Vec<Vec<Operation>> = (0..=3)
        .flat_map(|size| iter::repeat_n(operations.iter().cloned(), size).multi_cartesian_product())
        .collect();
    combinations
        .iter()
        .map(|combination| {
            let mut microwave = Microwave::new();
            microwave.perform_multiple(combination);
            microwave.result()
        })
        .unique()
        .sum()
}

pub fn solve_part2(input: &str) -> u32 {
    let available_operations = parse_input(input);
    let mut results: HashMap<u32, Vec<Operation>> = HashMap::new();
    results.insert(0, vec![]);
    let mut searching_lengths = 0;
    loop {
        let count = results.len();
        let to_analyze: Vec<Vec<Operation>> = results
            .values()
            .filter(|operations| operations.len() == searching_lengths)
            .cloned()
            .collect();
        let mut new_results: HashMap<u32, Vec<Operation>> = to_analyze
            .into_iter()
            .flat_map(|operations| {
                available_operations.iter().cloned().map(move |available| {
                    let mut new_analyze: Vec<Operation> = operations.to_vec();
                    new_analyze.push(available);
                    new_analyze.clone()
                })
            })
            .map(|operations| {
                let mut microwave = Microwave::new();
                microwave.perform_multiple_limited(&operations);
                (microwave.result(), operations)
            })
            .collect();

        new_results.extend(results);
        results = new_results;

        searching_lengths += 1;
        if results.len() == count {
            break;
        }
    }
    results.keys().sum()
}

fn parse_input(input: &str) -> Vec<Operation> {
    input
        .trim_end_matches('\n')
        .split(" ")
        .map(Operation::from)
        .collect()
}

struct Microwave {
    value: String,
}

impl Microwave {
    fn new() -> Self {
        Self {
            value: "0".to_string(),
        }
    }

    fn perform(&mut self, operation: &Operation) {
        match operation {
            Operation::Append(add) => {
                self.value = format!("{}{add}", self.value);
            }
            Operation::Multiply(mul) => {
                let number = self.value.parse::<u32>().unwrap_or(0);
                self.value = (number * mul).to_string();
            }
            Operation::Divide(div) => {
                let number = self.value.parse::<u32>().unwrap_or(0);
                self.value = (number / div).to_string();
            }
            Operation::Replace(from, to) => {
                self.value = self.value.replace(&from.to_string(), &to.to_string());
            }
            Operation::Octal => {
                let octal = format!("{:o}", self.value.parse::<i32>().unwrap_or(0));
                self.value = octal;
            }
            Operation::Remove => {
                if self.value != "0" {
                    let length = self.value.len().saturating_sub(1);
                    self.value.truncate(length);
                }
            }
        }
    }

    fn perform_multiple(&mut self, operations: &[Operation]) {
        for operation in operations {
            self.perform(operation);
        }
    }

    fn perform_limited(&mut self, operation: &Operation) {
        let current = self.value.clone();
        self.perform(operation);
        if self.value.len() > 4 {
            self.value = current;
        }
    }

    fn perform_multiple_limited(&mut self, operations: &[Operation]) {
        for operation in operations {
            self.perform_limited(operation);
        }
    }

    fn result(&self) -> u32 {
        self.value.parse().unwrap_or(0)
    }
}

#[derive(Clone, Debug)]
enum Operation {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Remove,
}

impl From<&str> for Operation {
    fn from(value: &str) -> Self {
        let instruction = value.trim_start_matches('[').trim_end_matches(']');
        match instruction {
            "oct" => Operation::Octal,
            "bksp" => Operation::Remove,
            _ if instruction.starts_with('*') => {
                let number = instruction.trim_start_matches("*");
                Operation::Multiply(number.parse().unwrap())
            }
            _ if instruction.starts_with('/') => {
                let number = instruction.trim_start_matches("/");
                Operation::Divide(number.parse().unwrap())
            }
            _ if instruction.contains("->") => {
                let (from, to) = instruction.split_once("->").unwrap();
                Operation::Replace(from.parse().unwrap(), to.parse().unwrap())
            }
            _ => Operation::Append(instruction.parse().unwrap()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appends_number_to_end() {
        let mut microwave = Microwave::new();
        microwave.perform(&Operation::Append(5));
        assert_eq!(5, microwave.result());
        microwave.perform(&Operation::Append(9));
        assert_eq!(59, microwave.result());
    }

    #[test]
    fn multiplies_number_inside() {
        let mut microwave = Microwave::new();
        microwave.perform(&Operation::Multiply(8));
        assert_eq!(0, microwave.result());
        microwave.perform(&Operation::Append(5));
        microwave.perform(&Operation::Multiply(5));
        assert_eq!(25, microwave.result());
    }

    #[test]
    fn divides_number_inside() {
        let mut microwave = Microwave::new();
        microwave.perform(&Operation::Divide(3));
        assert_eq!(0, microwave.result());
        microwave.perform(&Operation::Append(2));
        microwave.perform(&Operation::Append(5));
        microwave.perform(&Operation::Divide(7));
        assert_eq!(3, microwave.result());
    }

    #[test]
    fn replaces_numbers_inside() {
        let mut microwave = Microwave::new();
        microwave.perform(&Operation::Replace(1, 2));
        assert_eq!(0, microwave.result());
        microwave.perform(&Operation::Replace(0, 5));
        assert_eq!(5, microwave.result());
        microwave.perform(&Operation::Append(2));
        microwave.perform(&Operation::Append(2));
        microwave.perform(&Operation::Replace(2, 4));
        assert_eq!(544, microwave.result());
    }

    #[test]
    fn replaces_value_with_octal() {
        let mut microwave = Microwave::new();
        microwave.perform(&Operation::Octal);
        assert_eq!(0, microwave.result());
        microwave.perform(&Operation::Append(4));
        microwave.perform(&Operation::Append(2));
        microwave.perform(&Operation::Octal);
        assert_eq!(52, microwave.result());
    }

    #[test]
    fn removes_last_number() {
        let mut microwave = Microwave::new();
        microwave.perform(&Operation::Remove);
        assert_eq!(0, microwave.result());
        microwave.perform(&Operation::Append(4));
        microwave.perform(&Operation::Append(2));
        microwave.perform(&Operation::Remove);
        assert_eq!(4, microwave.result());
    }
}
