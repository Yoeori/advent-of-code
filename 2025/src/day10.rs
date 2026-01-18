use std::collections::{HashSet, VecDeque};

use crate::puzzle::Puzzle;

pub(crate) struct Day10;
impl Puzzle for Day10 {
    type Part1 = usize;
    type Part2 = usize;

    fn solve(&self, inp: &str) -> (Self::Part1, Self::Part2) {
        let problems: Vec<_> = inp.lines().map(parse_line).collect();

        let part_one: Option<usize> = problems
            .iter()
            .map(|(goal, masks, _, _)| bfs(*goal, masks))
            .sum();

        (part_one.unwrap(), 0)
    }
}

fn bfs(goal: u16, masks: &[u16]) -> Option<usize> {
    let mut queue: VecDeque<(usize, u16)> = VecDeque::new();
    queue.push_back((0, 0));

    while let Some((count, cur)) = queue.pop_front() {
        if cur == goal {
            return Some(count);
        }

        for &mask in masks.iter() {
            queue.push_back((count + 1, cur ^ mask));
        }
    }

    None
}

fn parse_line(line: &str) -> (u16, Vec<u16>, Vec<i16>, Vec<HashSet<u16>>) {
    // Goal / masks / joltages
    let (goal_str, right) = line.split_once("] ").unwrap();
    let (mask_str, joltages_str) = right.split_once(" {").unwrap();

    let goal = goal_str[1..]
        .chars()
        .rev()
        .fold(0, |c, v| (c << 1) + (if v == '#' { 1 } else { 0 }));

    let masks: Vec<u16> = mask_str
        .split(' ')
        .map(|s| {
            s[1..s.len() - 1]
                .split(',')
                .map(|v| v.parse().unwrap())
                .fold(0, |c, v: u16| c + (1 << v))
        })
        .collect();

    let joltages: Vec<i16> = joltages_str[..joltages_str.len() - 1]
        .split(',')
        .map(|x| x.parse().unwrap())
        .collect();

    // Deps: for each joltage, an array of buttons which influence the joltage
    let deps = mask_str.split(' ').enumerate().fold(
        vec![HashSet::new(); joltages.len()],
        |mut cur: Vec<HashSet<u16>>, (i, s)| {
            for v in s[1..s.len() - 1]
                .split(',')
                .map(|d| d.parse::<usize>().unwrap())
            {
                cur[v].insert(i as u16);
            }
            cur
        },
    );

    (goal, masks, joltages, deps)
}
