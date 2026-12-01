use std::collections::HashMap;

pub fn solve_part1(input: &str) -> u32 {
    let ids = parse_input(input);
    let grouped = group_ids(&ids);
    let mut entries: Vec<_> = grouped.into_iter().collect();
    entries.sort_by(|(_, a), (_, b)| b.cmp(a));
    multiply_top_three(&entries)
}

pub fn solve_part2(input: &str) -> u32 {
    let ids = parse_input(input);
    let grouped = group_ids(&ids);
    let mut entries: Vec<_> = grouped.into_iter().collect();
    entries.sort_by_key(|(_, a)| *a);
    multiply_top_three(&entries)
}

fn group_ids(ids: &[u32]) -> HashMap<u32, u32> {
    let mut grouped = HashMap::new();
    ids.iter().for_each(|&id| {
        grouped
            .entry(id)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    });
    grouped
}

fn multiply_top_three(entries: &[(u32, u32)]) -> u32 {
    entries
        .iter()
        .take(3)
        .map(|(id, _)| *id)
        .reduce(|a, b| a * b)
        .unwrap()
}

fn parse_input(input: &str) -> Vec<u32> {
    input.lines().map(|line| line.parse().unwrap()).collect()
}
