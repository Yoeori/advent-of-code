use std::{cmp::Reverse, collections::HashMap};

use crate::puzzle::Puzzle;

pub(crate) struct Day01;
impl Puzzle for Day01 {
    type Part1 = u64;
    type Part2 = u64;

    fn solve(&self, inp: &str) -> (Self::Part1, Self::Part2) {
        let ns = inp.lines().map(|l| l.parse::<u64>().unwrap());
        let mut counts: HashMap<u64, u32> = HashMap::new();

        for n in ns {
            *counts.entry(n).or_insert(0) += 1;
        }

        let mut counts = counts.into_iter().collect::<Vec<(u64, u32)>>();
        counts.sort_by_key(|&(_, count)| Reverse(count));

        (
            counts.iter().take(3).map(|&(v, _)| v).product(),
            counts.iter().rev().take(3).map(|&(v, _)| v).product(),
        )
    }
}
