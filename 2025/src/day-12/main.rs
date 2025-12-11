#![allow(unused, clippy::needless_return, clippy::ptr_arg)]

use itertools::Itertools;
use pathfinding::prelude::count_paths;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

const INPUT: &str = include_str!("input.txt");

const EXAMPLE: &str = "

";

type Int = usize;

fn main() {
    println!("Part 2: {:?}", solve(Part::Part1, INPUT));
    println!("Part 2: {:?}", solve(Part::Part2, INPUT));
}

enum Part {
    Part1,
    Part2,
}

pub trait MyItertools: Iterator {
    fn collect_hashset(self) -> HashSet<Self::Item>
    where
        Self: Sized,
        Self::Item: Eq + Hash,
    {
        self.collect()
    }

    fn collect_hashmap<K, V>(self) -> HashMap<K, V>
    where
        Self: Sized,
        Self::Item: Into<(K, V)>,
        K: Eq + Hash,
    {
        self.map(Into::into).collect()
    }
}

impl<I: Iterator> MyItertools for I {}

fn solve(part: Part, str: &str) -> Int {
    match part {
        Part::Part1 => todo!(),
        Part::Part2 => todo!(),
    }
}

#[cfg(test)]
mod test {
    use super::*;

    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case::part1_example(Part::Part1, EXAMPLE, 5)]
    // #[case::part1_input(Part::Part1, INPUT, 791)]
    // #[case::part2_example(Part::Part2, EXAMPLE, 2)]
    // #[case::part2_input(Part::Part2, INPUT, 520476725037672)]
    fn solves_correctly(#[case] part: Part, #[case] data: &str, #[case] expected: Int) {
        assert_eq!(solve(part, data), expected);
    }
}
