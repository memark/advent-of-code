#![allow(unused)]

use std::hash::Hash;
use std::{
    collections::{HashMap, HashSet},
    num::ParseIntError,
    str::FromStr,
};

use itertools::Itertools;
use pathfinding::prelude::bfs;
use rayon::prelude::{IntoParallelRefIterator, ParallelIterator};

#[allow(unused)]
const INPUT: &str = include_str!("input.txt");

#[allow(unused)]
const EXAMPLE: &str = "
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

fn main() {
    println!("Part 1: {:?}", solve(Part::Part1, INPUT));
    // println!("Part 2: {:?}", solve(Part::Part2, INPUT));
}

type Int = usize;

#[allow(unused)]
enum Part {
    Part1,
    Part2,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Hash)]
struct Node(Int);

impl FromStr for Node {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse().map(Self)
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Hash)]
struct Count(Int);

impl From<Int> for Count {
    fn from(value: Int) -> Self {
        Self(value)
    }
}

fn solve(part: Part, str: &str) -> Int {
    let one_way_connections = str
        .trim()
        .lines()
        .flat_map(|l| {
            let (pre, post) = l.split_once('-').unwrap();
            post.split(',')
                .map(|p| (pre.parse::<Node>().unwrap(), p.parse::<Node>().unwrap()))
        })
        .sorted();

    let two_way_connections = one_way_connections
        .clone()
        .chain(one_way_connections.map(|(a, b)| (b, a)))
        .sorted()
        .collect_vec();

    let num_connections = two_way_connections
        .iter()
        .counts_by(|c| c.0)
        .into_iter()
        .map(|(node, n)| (node, n.into()))
        .collect::<HashMap<Node, Count>>();

    let with_count = |k: Count| {
        num_connections
            .iter()
            .filter(move |&(_, &c)| c == k)
            .map(|(&n, _)| n)
    };

    let corners = with_count(2.into()).collect_hashset();
    assert_eq!(corners.len(), 4);

    let mids = with_count(4.into()).collect_vec();

    let group_map = two_way_connections.iter().copied().into_group_map();

    let node_with_longest_distance = mids
        .par_iter()
        .map(|&node| bfs(&node, |&n| group_map[&n].clone(), |&n| corners.contains(&n)).unwrap())
        .max_by_key(|x| x.len())
        .unwrap()[0];

    node_with_longest_distance.0
}

pub trait MyItertools: Iterator {
    fn collect_hashset(self) -> HashSet<Self::Item>
    where
        Self: Sized,
        Self::Item: Eq + Hash,
    {
        self.collect()
    }
}

impl<I: Iterator> MyItertools for I {}

#[cfg(test)]
mod test {
    use super::*;

    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case::part1_example(Part::Part1, EXAMPLE, 6)]
    #[case::part1_input(Part::Part1, INPUT, 1360)]
    // #[case::part2_example(Part::Part2, EXAMPLE, 35332647)]
    // #[case::part2_input(Part::Part2, INPUT, 41879145)]
    fn solves_correctly(#[case] part: Part, #[case] data: &str, #[case] expected: Int) {
        assert_eq!(solve(part, data), expected);
    }
}
