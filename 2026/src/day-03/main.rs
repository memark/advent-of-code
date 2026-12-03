#![allow(unused)]

use itertools::Itertools;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

const INPUT: &str = include_str!("input.txt");

const EXAMPLE: &str = "
.##..
.##.#
.....
#.##.
..##.
";

fn main() {
    println!("Part 1: {:?}", solve(Part::Part1, INPUT));
    // println!("Part 2: {:?}", solve(Part::Part2, INPUT));
}

enum Part {
    Part1,
    Part2,
}

type Int = usize;

fn solve(part: Part, str: &str) -> Int {
    let squares = str
        .trim()
        .lines()
        .map(|l| l.trim())
        .enumerate()
        .flat_map(|(x, l)| l.chars().enumerate().map(move |(y, c)| ((x, y), c)))
        .filter(|&(_, c)| c == '#')
        .map(|((x, y), _)| (x, y))
        .collect_hashset(); // BTreeSet for perf?
    // dbg!(&squares);

    // gå igenom alla coords i ordning
    // let b = squares.iter().filter(|(x, y)| squares.contains(&(*x, *y)) && squares.contains(&(*x, *y)));

    let c = squares
        .iter()
        .combinations(2)
        .filter(|a| {
            assert_eq!(a.len(), 2);
            let (x1, y1) = *a[0];
            let (x2, y2) = *a[1];
            // dbg!("evaluating possible square", *a[0], *a[1]);
            if x1 == x2 || y1 == y2 {
                return false;
            }
            if (x1).abs_diff(x2) != y1.abs_diff(y2) {
                return false;
            }
            squares.contains(&(x1, y2)) && squares.contains(&(x2, y1))
        })
        .map(|a| (*a[0], *a[1]))
        .sorted()
        //_
        .collect_vec();
    // dbg!(&c);

    // gå igenom alla par av coord och kolla om hela kvadraten finns

    c.len() / 2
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
    #[case::part1_example(Part::Part1, EXAMPLE, 16)]
    // #[case::part1_example(Part::Part1, "roygbv", 11)]
    // #[case::part1_example(Part::Part1, "vbgyor", 30)]
    // #[case::part1_example(Part::Part1, "vvvvvv", 35)]
    // #[case::part1_input(Part::Part1, INPUT, 3958)]
    // #[case::part2_input(Part::Part2, INPUT, 544753692)]
    fn solves_correctly(#[case] part: Part, #[case] data: &str, #[case] expected: Int) {
        assert_eq!(solve(part, data), expected);
    }
}
