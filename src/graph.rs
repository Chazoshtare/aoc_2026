use std::collections::{HashMap, HashSet};

pub struct Graph {
    nodes: HashSet<u32>,
    connections: HashSet<(u32, u32)>,
    adjacencies: HashMap<u32, Vec<u32>>,
}

impl Graph {
    pub fn from_connections(connections: HashSet<(u32, u32)>) -> Self {
        let nodes = Self::list_nodes(&connections);
        let adjacencies = Self::build_adjacencies(&connections);
        Self {
            nodes,
            connections,
            adjacencies,
        }
    }

    pub fn distance(&self, from: u32, to: u32) -> u32 {
        if from == to {
            return 0;
        }
        let mut distance = 0;
        let mut reached: HashSet<u32> = HashSet::from([from]);
        let mut to_search: Vec<u32> = vec![from];
        loop {
            let mut new_search: Vec<u32> = vec![];
            for current in &to_search {
                self.adjacencies[current]
                    .iter()
                    .filter(|node| reached.insert(**node))
                    .for_each(|node| new_search.push(*node));
            }
            to_search = new_search;

            distance += 1;
            if to_search.contains(&to) {
                return distance;
            }
        }
    }

    pub fn nodes_with_n_edges(&self, n: u32) -> HashSet<u32> {
        let mut occurrences = HashMap::new();
        for (from, to) in &self.connections {
            occurrences
                .entry(from)
                .and_modify(|count| *count += 1)
                .or_insert(1);
            occurrences
                .entry(to)
                .and_modify(|count| *count += 1)
                .or_insert(1);
        }
        occurrences
            .iter()
            .filter(|(_, count)| **count == n)
            .map(|(node, _)| **node)
            .collect()
    }

    fn list_nodes(connections: &HashSet<(u32, u32)>) -> HashSet<u32> {
        connections
            .iter()
            .flat_map(|(a, b)| vec![*a, *b].into_iter())
            .collect()
    }

    fn build_adjacencies(connections: &HashSet<(u32, u32)>) -> HashMap<u32, Vec<u32>> {
        let mut adjacency: HashMap<u32, Vec<u32>> = HashMap::new();
        for &(a, b) in connections {
            adjacency.entry(a).or_default().push(b);
            adjacency.entry(b).or_default().push(a);
        }
        adjacency
    }
}
