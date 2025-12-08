#![allow(unused)]

use itertools::Itertools;
use pathfinding::prelude::count_paths;
use std::collections::HashSet;
use std::hash::Hash;

const INPUT: &str = include_str!("input.txt");

type Int = i64;

const EXAMPLE: &str = "
7,1
11,1
11,7
9,7
9,5
2,5
2,3
7,3
";

fn main() {
    // println!("Part 1: {:?}", solve(Part::Part1, INPUT));
    println!("Part 2: {:?}", solve(Part::Part2, EXAMPLE));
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
}

impl<I: Iterator> MyItertools for I {}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Copy)]
struct Pos(Int, Int);

impl Pos {
    fn new((a, b): (Int, Int)) -> Self {
        Self(a, b)
    }

    fn area_with(&self, other: Self) -> Int {
        ((self.0 - other.0).abs() + 1) * ((self.1 - other.1).abs() + 1)
    }
}

fn solve(part: Part, str: &str) -> Int {
    match part {
        Part::Part1 => {
            let tiles = str
                .trim()
                .lines()
                .map(|l| {
                    l.split(',')
                        .map(|v| v.parse::<Int>().unwrap())
                        .collect_tuple::<(_, _)>()
                        .map(Pos::new)
                        .unwrap()
                })
                .collect_vec();

            let pairs = tiles
                .iter()
                .cloned()
                .tuple_combinations::<(_, _)>()
                .map(|(t1, t2)| t1.area_with(t2))
                .sorted()
                .collect_vec();

            *pairs.last().unwrap()
        }
        Part::Part2 => 0,
    }
}

#[cfg(test)]
mod test {
    use super::*;

    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case::part1_example(Part::Part1, EXAMPLE, 50)]
    #[case::part1_input(Part::Part1, INPUT, 4743645488)]
    // #[case::part2_example(Part::Part2, EXAMPLE, 24)]
    // #[case::part2_input(Part::Part2, INPUT, )]
    fn solves_correctly(#[case] part: Part, #[case] data: &str, #[case] expected: Int) {
        assert_eq!(solve(part, data), expected);
    }
}
