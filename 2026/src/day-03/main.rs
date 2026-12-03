#![allow(unused)]

use itertools::Itertools;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

const INPUT: &str = include_str!("input.txt");

const EXAMPLE: &str = "
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
";

fn main() {
    // println!("Part 1: {:?}", solve(Part::Part1, INPUT));
    println!("Part 2: {:?}", solve(Part::Part2, EXAMPLE));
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
        .collect_hashset();

    let c = squares
        .iter()
        .array_combinations::<2>()
        .sorted_by_key(|&[&(x1, y1), &(x2, y2)]| (x1, y1, x2, y2))
        .filter(|&[&(x1, y1), &(x2, y2)]| {
            if x1 == x2 || y1 == y2 {
                return false;
            }
            if (x1).abs_diff(x2) != y1.abs_diff(y2) {
                // return false;
            }
            // squares.contains(&(x1, y2)) && squares.contains(&(x2, y1))

            let m = squares
                .iter()
                .filter(|&&(sx, sy)| {
                    let d1 = dist_mh(sx, sy, x1, y1);
                    let d2 = dist_mh(sx, sy, x2, y2);
                    d1 == d2
                })
                .sorted()
                .collect_vec();

            if !m.is_empty() {
                dbg!((x1, y1), (x2, y2), m.len(), &m);
            }

            // assert!(m.len() == 0 || m.len() == 2);

            // dbg!((x1, y1, x2, y2));
            // dbg!(&m);

            m.len() >= 2
        })
        .map(|a| (*a[0], *a[1]))
        .sorted()
        .collect_vec();

    c.len() / 2
}

fn dist(x1: Int, y1: Int, x2: Int, y2: Int) -> f64 {
    let xd = (x1 as isize - x2 as isize).abs();
    let yd = (y1 as isize - y2 as isize).abs();
    let d = (xd.pow(2) + yd.pow(2));

    (d as f64).sqrt()
}

fn dist_mh(x1: Int, y1: Int, x2: Int, y2: Int) -> Int {
    let xd = (x1 as isize - x2 as isize).abs();
    let yd = (y1 as isize - y2 as isize).abs();
    (xd + yd) as Int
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
    // #[case::part1_example(Part::Part1, EXAMPLE, 16)]
    // #[case::part1_example(Part::Part1, "roygbv", 11)]
    // #[case::part1_example(Part::Part1, "vbgyor", 30)]
    // #[case::part1_example(Part::Part1, "vvvvvv", 35)]
    #[case::part1_input(Part::Part1, INPUT, 288)]
    // #[case::part2_input(Part::Part2, INPUT, 544753692)]
    fn solves_correctly(#[case] part: Part, #[case] data: &str, #[case] expected: Int) {
        assert_eq!(solve(part, data), expected);
    }
}
