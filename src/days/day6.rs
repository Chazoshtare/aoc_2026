use std::{
    cmp::{max, min},
    collections::{HashMap, HashSet},
};

use crate::graph::Graph;

pub fn solve_part1(input: &str) -> u32 {
    let connections = parse_input(input);
    let graph = Graph::from_connections(connections);
    let corners = graph.nodes_with_n_edges(2);
    let middles = graph.nodes_with_n_edges(4);

    for middle in &middles {
        let distances: Vec<u32> = corners
            .iter()
            .map(|corner| graph.distance(*middle, *corner))
            .collect();
        let first = distances.first().unwrap();
        if distances.iter().all(|distance| distance == first) {
            return *middle;
        }
    }
    eprintln!("task 5 part 1 - no middle found!");
    0
}

pub fn solve_part2(input: &str) -> u32 {
    let connections = parse_input(input);
    let graph = Graph::from_connections(connections);
    let edges = graph.nodes_with_n_edges(3);

    let known = HashMap::from([(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]);
    let mut new_known = known.clone();

    for target in edges {
        let candidates = possible_locations(&graph, &known, target);
        if candidates.len() == 1 {
            let only_candidate = candidates.into_iter().next().unwrap();
            new_known.insert(target, only_candidate);
        }
    }

    let target = 2026;
    let candidates = possible_locations(&graph, &new_known, target);
    if candidates.len() == 1 {
        let (x, y) = candidates.into_iter().next().unwrap();
        println!("Found solution - node: {target}, coords: {x},{y}");
        format!("{x}{y}").parse().unwrap()
    } else {
        0
    }
}

fn possible_locations(
    graph: &Graph,
    known: &HashMap<u32, (i32, i32)>,
    target: u32,
) -> HashSet<(i32, i32)> {
    let (closest, _) = known
        .keys()
        .map(|node| (*node, graph.distance(*node, target)))
        .min_by(|(_, a_distance), (_, b_distance)| a_distance.cmp(b_distance))
        .unwrap();

    let (closest_x, closest_y) = known[&closest];
    let closest_distance = graph.distance(closest, target) as i32;
    let mut candidates = HashSet::new();
    for delta_x in -closest_distance..=closest_distance {
        let remainder = closest_distance - delta_x.abs();
        for delta_y in [-remainder, remainder] {
            let new_x = closest_x + delta_x;
            let new_y = closest_y + delta_y;
            let is_candidate = known.iter().all(|(node, (xa, ya))| {
                let distance = graph.distance(*node, target);
                let manhattan = raw_manhattan_distance(*xa, new_x, *ya, new_y);
                distance == manhattan as u32
            });
            if is_candidate {
                candidates.insert((new_x, new_y));
            }
        }
    }
    candidates
}

fn raw_manhattan_distance(xa: i32, xb: i32, ya: i32, yb: i32) -> i32 {
    (xa - xb).abs() + (ya - yb).abs()
}

fn parse_input(input: &str) -> HashSet<(u32, u32)> {
    input
        .lines()
        .flat_map(|line| {
            let (source, destinations) = line.split_once('-').unwrap();
            let from = source.parse().unwrap();
            destinations
                .split(',')
                .map(|to| to.parse().unwrap())
                .map(move |to| (min(from, to), max(from, to)))
        })
        .collect()
}
