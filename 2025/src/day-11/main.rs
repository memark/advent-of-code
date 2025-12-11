#![allow(unused, clippy::needless_return, clippy::ptr_arg)]

use itertools::Itertools;
use pathfinding::prelude::count_paths;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

const INPUT: &str = include_str!("input.txt");

const EXAMPLE_1: &str = "
aaa: you hhh
you: bbb ccc
bbb: ddd eee
ccc: ddd eee fff
ddd: ggg
eee: out
fff: out
ggg: out
hhh: ccc fff iii
iii: out
";

const EXAMPLE_2: &str = "
svr: aaa bbb
aaa: fft
fft: ccc
bbb: tty
tty: ccc
ccc: ddd eee
ddd: hub
hub: fff
eee: dac
dac: fff
fff: ggg hhh
ggg: out
hhh: out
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
    let mut parsed = str
        .trim()
        .lines()
        .map(|l| {
            l.split_once(':')
                .map(|(a, b)| (a, b.trim().split(' ').collect_vec()))
                .unwrap()
        })
        .collect_hashmap();

    let count = |start: &str, end: &str| {
        count_paths(
            start,
            |&x| parsed.get(x).cloned().unwrap_or_default(),
            |&x| x == end,
        )
    };

    match part {
        Part::Part1 => count("you", "out"),
        Part::Part2 => {
            (count("svr", "dac") * count("dac", "fft") * count("fft", "out"))
                + (count("svr", "fft") * count("fft", "dac") * count("dac", "out"))
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case::part1_example(Part::Part1, EXAMPLE_1, 5)]
    #[case::part1_input(Part::Part1, INPUT, 791)]
    #[case::part2_example(Part::Part2, EXAMPLE_2, 2)]
    #[case::part2_input(Part::Part2, INPUT, 520476725037672)]
    fn solves_correctly(#[case] part: Part, #[case] data: &str, #[case] expected: Int) {
        assert_eq!(solve(part, data), expected);
    }
}
