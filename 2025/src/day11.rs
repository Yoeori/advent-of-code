use std::collections::{HashMap, HashSet};

use crate::puzzle::Puzzle;

pub(crate) struct Day11;
impl Puzzle for Day11 {
    type Part1 = u64;
    type Part2 = u64;

    fn solve(&self, inp: &str) -> (Self::Part1, Self::Part2) {
        let ajl: HashMap<&str, Vec<&str>> = inp
            .lines()
            .map(|line| {
                let (node, edges) = line.split_once(": ").unwrap();
                (node, edges.split(' ').collect::<Vec<&str>>())
            })
            .collect();

        // Create a topological sorting using DFS
        let mut stack = Vec::new();
        let mut visited = HashSet::new();
        dfs(&ajl, "you", &mut stack, &mut visited);
        dfs(&ajl, "svr", &mut stack, &mut visited);

        let part_one = count_paths(&ajl, &stack, "you", "out", vec![]);
        let part_two = count_paths(&ajl, &stack, "svr", "out", vec!["dac", "fft"]);

        (part_one.unwrap(), part_two.unwrap())
    }
}

fn dfs<'a>(
    ajl: &HashMap<&'a str, Vec<&'a str>>,
    cur: &'a str,
    stack: &mut Vec<&'a str>,
    visited: &mut HashSet<&'a str>,
) {
    if !ajl.contains_key(cur) {
        return;
    }

    visited.insert(cur);

    for neighbour in ajl.get(cur).unwrap() {
        if visited.contains(neighbour) {
            continue;
        }

        dfs(ajl, neighbour, stack, visited);
    }

    stack.push(cur);
}

fn count_paths<'a>(
    ajl: &HashMap<&'a str, Vec<&'a str>>,
    stack: &Vec<&'a str>,

    from: &'a str,
    to: &'a str,
    through: Vec<&'a str>,
) -> Option<u64> {
    let mut count: HashMap<&str, (u64, u8)> = HashMap::new();
    count.insert(from, (1, 0));

    for node in stack.iter().rev() {
        let Some(&(node_count, node_found)) = count.get(node) else {
            continue;
        };

        let node_found = node_found + if through.contains(node) { 1 } else { 0 };

        for neighbour in ajl.get(node).unwrap_or(&Vec::new()) {
            let neighbour_value = count.entry(neighbour).or_insert((0, 0));

            if neighbour_value.1 < node_found {
                *neighbour_value = (node_count, node_found);
            } else if neighbour_value.1 == node_found {
                *neighbour_value = (node_count + neighbour_value.0, node_found);
            }
        }
    }

    count.get(to).map(|v| v.0)
}
