use std::cmp;

pub fn solve_part1(input: &str) -> u32 {
    let barcodes = parse_input(input);
    barcodes
        .iter()
        .map(|barcode| shortest_instruction_length(barcode))
        .sum()
}

pub fn solve_part2(input: &str) -> u32 {
    let fragments = parse_input(input);
    let barcode: Vec<char> = fragments.into_iter().flatten().collect();
    shortest_instruction_length(&barcode)
}

fn shortest_instruction_length(barcode: &[char]) -> u32 {
    let mut split = 1;
    loop {
        let clashed = barcode
            .chunks(split)
            .fold(vec![], |acc, e| clash_chars(&acc, e));
        if !clashed.contains(&'x') {
            break;
        }
        split += 1;
    }
    u32::try_from(split).expect("split was longer than u32 bounds")
}

fn clash_chars(a: &[char], b: &[char]) -> Vec<char> {
    let length = cmp::max(a.len(), b.len());
    let mut clashed = vec![];
    for i in 0..length {
        let char_a = a.get(i).unwrap_or(&'?');
        let char_b = b.get(i).unwrap_or(&'?');
        clashed.push(clash(*char_a, *char_b));
    }
    clashed
}

fn clash(a: char, b: char) -> char {
    if a == b {
        return a;
    }
    if a == '?' {
        return b;
    }
    if b == '?' {
        return a;
    }
    'x'
}

fn parse_input(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|line| line.chars().collect()).collect()
}
