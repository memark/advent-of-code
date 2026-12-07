#![allow(unused)]

use std::{
    collections::{HashMap, HashSet},
    iter,
    num::ParseIntError,
    str::FromStr,
    string::ParseError,
};
use std::{fmt::Display, hash::Hash};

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
    // println!("Part 1: {:?}", solve(Part::Part1, INPUT));
    println!("Part 2: {:?}", solve(Part::Part2, INPUT));
}

type Int = isize;

#[allow(unused)]
enum Part {
    Part1,
    Part2,
}

#[allow(clippy::enum_variant_names)]
#[derive(Debug, Clone, PartialEq, Eq)]
enum Instruction {
    IsAt(Name, Pos),
    IsFrom(Name, Diff, Name),
    IsBetween(Name, Name, Name),
}

impl Instruction {
    fn locates(&self, name: &Name) -> bool {
        match self {
            IsAt(self_name, _) => self_name == name,
            IsFrom(self_name, _, _) => self_name == name,
            IsBetween(self_name, _, _) => self_name == name,
        }
    }

    fn mentions(&self, name: &Name) -> bool {
        match self {
            IsAt(_, _) => false,
            IsFrom(_, _, other_name) => other_name == name,
            IsBetween(_, other_name_1, other_name_2) => {
                other_name_1 == name || other_name_2 == name
            }
        }
    }
}

impl FromStr for Instruction {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let is_at = Regex::new(r"(?<n1>\w+) is at (?<x>\d+),(?<y>\d+)").unwrap();
        let is_from =
            Regex::new(r"(?<n1>\w+) is (?<dx>[+-]\d+),(?<dy>[+-]\d+) from (?<n2>\w+)").unwrap();
        let is_between = Regex::new(r"(?<n1>\w+) is between (?<n2>\w+) and (?<n3>\w+)").unwrap();

        let l = s;
        if let Some(caps) = is_at.captures(l) {
            Ok(IsAt(
                Name(caps["n1"].into()),
                Pos(caps["x"].parse().unwrap(), caps["y"].parse().unwrap()),
            ))
        } else if let Some(caps) = is_from.captures(l) {
            Ok(IsFrom(
                Name(caps["n1"].into()),
                Diff(caps["dx"].parse().unwrap(), caps["dy"].parse().unwrap()),
                Name(caps["n2"].into()),
            ))
        } else if let Some(caps) = is_between.captures(l) {
            Ok(IsBetween(
                Name(caps["n1"].into()),
                Name(caps["n2"].into()),
                Name(caps["n3"].into()),
            ))
        } else {
            panic!("Unmatched: '{l}'");
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Name(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Pos(Int, Int);

impl Display for Pos {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.0, self.1)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Diff(Int, Int);

fn solve(part: Part, str: &str) -> String {
    let instructions = str
        .trim()
        .lines()
        .map(|l| l.parse::<Instruction>().unwrap())
        .collect_vec();

    match part {
        Part::Part1 => {
            let pos = resolve_name(&instructions, &Name("SHOVEL".into()), &[]).unwrap();
            format!("{pos}")
        }
        Part::Part2 => {
            let pos = resolve_name(&instructions, &Name("X".into()), &[]).unwrap();
            format!("{pos}")
        }
    }
}

fn resolve_name(instructions: &[Instruction], name: &Name, visited: &[Instruction]) -> Option<Pos> {
    let preferred = instructions
        .iter()
        .filter(|i| i.locates(name) && !visited.contains(i))
        .collect_vec();

    let fallback = instructions
        .iter()
        .filter(|i| i.mentions(name) && !visited.contains(i))
        .collect_vec();

    if !preferred.is_empty() {
        dbg!(&name, &preferred);
        preferred
            .iter()
            .filter_map(|p| {
                let visited_new = visited
                    .iter()
                    .cloned()
                    .chain(iter::once((*p).clone()))
                    .collect_vec();
                Some(match p {
                    IsAt(_, pos) => *pos,
                    IsFrom(_, diff, name1) => {
                        let p1 = resolve_name(instructions, name1, &visited_new)?;
                        Pos((p1.0 + diff.0), (p1.1 + diff.1))
                    }
                    IsBetween(_, name1, name2) => {
                        let p1 = resolve_name(instructions, name1, &visited_new)?;
                        let p2 = resolve_name(instructions, name2, &visited_new)?;
                        Pos((p1.0 + p2.0) / 2, (p1.1 + p2.1) / 2)
                    }
                })
            })
            .exactly_one()
            .ok()
    } else if !fallback.is_empty() {
        dbg!(&name, &fallback);
        fallback
            .iter()
            .filter_map(|p| {
                let visited_new = visited
                    .iter()
                    .cloned()
                    .chain(iter::once((*p).clone()))
                    .collect_vec();

                Some(match p {
                    IsFrom(name1, diff, name2) if name == name2 => {
                        let p1 = resolve_name(instructions, name1, &visited_new)?;
                        Pos((p1.0 - diff.0), (p1.1 - diff.1))
                    }
                    IsBetween(name1, name2, name3) if name == name2 => {
                        let p1 = resolve_name(instructions, name1, &visited_new)?;
                        let p3 = resolve_name(instructions, name3, &visited_new)?;
                        Pos((2 * p1.0 - p3.0), (2 * p1.1 - p3.1))
                    }
                    IsBetween(name1, name2, name3) if name == name3 => {
                        let p1 = resolve_name(instructions, name1, &visited_new)?;
                        let p2 = resolve_name(instructions, name2, &visited_new)?;
                        Pos((2 * p1.0 - p2.0), (2 * p1.1 - p2.1))
                    }
                    _ => panic!(),
                })
            })
            .exactly_one()
            .ok()
    } else {
        None
    }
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
    #[case::part1_input(Part::Part1, INPUT, "17123,16607")]
    // #[case::part2_example(Part::Part2, EXAMPLE, "")]
    #[case::part2_input(Part::Part2, INPUT, "")]
    fn solves_correctly(#[case] part: Part, #[case] data: &str, #[case] expected: &str) {
        assert_eq!(solve(part, data), expected);
    }
}
