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
use regex::Regex;

use crate::Instruction::*;

#[allow(unused)]
const INPUT: &str = include_str!("input.txt");

#[allow(unused)]
const EXAMPLE: &str = "
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

fn main() {
    println!("Part 1: {:?}", solve(Part::Part1, EXAMPLE));
    // println!("Part 2: {:?}", solve(Part::Part2, INPUT));
}

type Int = isize;

#[allow(unused)]
enum Part {
    Part1,
    Part2,
}

#[derive(Debug)]
enum Instruction {
    IsAt(Name, Pos),
    IsFrom(Name, Diff, Name),
    IsBetween(Name, Name, Name),
}

#[derive(Debug)]
struct Name(String);

#[derive(Debug)]
struct Pos(Int, Int);

#[derive(Debug)]
struct Diff(Int, Int);

fn solve(part: Part, str: &str) -> &str {
    let is_at = Regex::new(r"(?<n1>\w+) is at (?<x>\d+),(?<y>\d+)").unwrap();
    let is_from =
        Regex::new(r"(?<n1>\w+) is (?<dx>[+-]\d+),(?<dy>[+-]\d+) from (?<n2>\w+)").unwrap();
    let is_between = Regex::new(r"(?<n1>\w+) is between (?<n2>\w+) and (?<n3>\w+)").unwrap();

    let hej = str
        .trim()
        .lines()
        .map(|l| {
            if let Some(caps) = is_at.captures(l) {
                IsAt(
                    Name(caps["n1"].into()),
                    Pos(caps["x"].parse().unwrap(), caps["y"].parse().unwrap()),
                )
            } else if let Some(caps) = is_from.captures(l) {
                IsFrom(
                    Name(caps["n1"].into()),
                    Diff(caps["dx"].parse().unwrap(), caps["dy"].parse().unwrap()),
                    Name(caps["n2"].into()),
                )
            } else if let Some(caps) = is_between.captures(l) {
                IsBetween(
                    Name(caps["n1"].into()),
                    Name(caps["n2"].into()),
                    Name(caps["n3"].into()),
                )
            } else {
                panic!("Unmatched: '{l}'");
            }
        })
        .collect_vec();

    dbg!(&hej);

    ""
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
    #[case::part1_example(Part::Part1, EXAMPLE, "10185,13797")]
    // #[case::part1_input(Part::Part1, INPUT, 1360)]
    // #[case::part2_example(Part::Part2, EXAMPLE, 35332647)]
    // #[case::part2_input(Part::Part2, INPUT, 41879145)]
    fn solves_correctly(#[case] part: Part, #[case] data: &str, #[case] expected: &str) {
        assert_eq!(solve(part, data), expected);
    }
}
