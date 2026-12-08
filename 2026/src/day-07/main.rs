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
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Instruction {
    IsAt(Name, Pos, String),
    IsFrom(Name, Diff, Name, String),
    IsBetween(Name, Name, Name, String),
}

impl Instruction {
    fn locates(&self, name: &Name) -> bool {
        match self {
            IsAt(self_name, _, _) => self_name == name,
            IsFrom(self_name, _, _, _) => self_name == name,
            IsBetween(self_name, _, _, _) => self_name == name,
        }
    }

    fn mentions(&self, name: &Name) -> bool {
        match self {
            IsAt(_, _, _) => false,
            IsFrom(_, _, other_name, _) => other_name == name,
            IsBetween(_, other_name_1, other_name_2, _) => {
                other_name_1 == name || other_name_2 == name
            }
        }
    }
}

impl FromStr for Instruction {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(caps) = Regex::new(r"(?<n1>\w+) is at (?<x>\d+),(?<y>\d+)")
            .unwrap()
            .captures(s)
        {
            Ok(IsAt(
                Name(caps["n1"].into()),
                Pos(caps["x"].parse().unwrap(), caps["y"].parse().unwrap()),
                s.into(),
            ))
        } else if let Some(caps) =
            Regex::new(r"(?<n1>\w+) is (?<dx>[+-]\d+),(?<dy>[+-]\d+) from (?<n2>\w+)")
                .unwrap()
                .captures(s)
        {
            Ok(IsFrom(
                Name(caps["n1"].into()),
                Diff(caps["dx"].parse().unwrap(), caps["dy"].parse().unwrap()),
                Name(caps["n2"].into()),
                s.into(),
            ))
        } else if let Some(caps) = Regex::new(r"(?<n1>\w+) is between (?<n2>\w+) and (?<n3>\w+)")
            .unwrap()
            .captures(s)
        {
            Ok(IsBetween(
                Name(caps["n1"].into()),
                Name(caps["n2"].into()),
                Name(caps["n3"].into()),
                s.into(),
            ))
        } else {
            panic!("Unmatched: '{s}'");
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Name(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Pos(Int, Int);

impl Display for Pos {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.0, self.1)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Diff(Int, Int);

fn solve(part: Part, str: &str) -> String {
    let instructions = str
        .trim()
        .lines()
        .map(|l| l.parse::<Instruction>().unwrap())
        .collect_vec();

    match part {
        Part::Part1 => resolve_name(&instructions, &Name("SHOVEL".into()), &[])
            .unwrap()
            .to_string(),
        Part::Part2 => {
            let instructions = generate_additional_instructions(&instructions);
            resolve_name(&instructions, &Name("X".into()), &[])
                .unwrap()
                .to_string()
        }
    }
}

fn generate_additional_instructions(instructions: &[Instruction]) -> Vec<Instruction> {
    let mut hej = instructions
        .iter()
        .array_combinations()
        .filter_map(|[i1, i2]| {
            if let (IsBetween(a1, b1, c1, _), IsBetween(a2, b2, c2, _)) = (i1, i2) {
                if a1 == a2 && b1 == b2 {
                    Some(IsFrom(
                        c1.clone(),
                        Diff(0, 0),
                        c2.clone(),
                        "generated".into(),
                    ))
                } else if a1 == a2 && c1 == c2 {
                    Some(IsFrom(
                        b1.clone(),
                        Diff(0, 0),
                        b2.clone(),
                        "generated".into(),
                    ))
                } else if (b1 == b2 && c1 == c2) || (b1 == c2 && c1 == b2) {
                    Some(IsFrom(
                        a1.clone(),
                        Diff(0, 0),
                        a2.clone(),
                        "generated".into(),
                    ))
                } else {
                    None
                }
            } else if let (IsFrom(a1, b1, c1, _), IsFrom(a2, b2, c2, _)) = (i1, i2) {
                if a1 == a2 && b1 == b2 {
                    Some(IsFrom(
                        c1.clone(),
                        Diff(0, 0),
                        c2.clone(),
                        "generated".into(),
                    ))
                } else if c1 == c2 && b1 == b2 {
                    Some(IsFrom(
                        a1.clone(),
                        Diff(0, 0),
                        a2.clone(),
                        "generated".into(),
                    ))
                } else {
                    None
                }
            } else {
                None
            }
            // None
        })
        .collect_vec();

    hej.extend_from_slice(instructions);
    hej
}

use cached::proc_macro::cached;

#[cached]
fn resolve_name(instructions: &[Instruction], name: &Name, visited: &[Instruction]) -> Option<Pos> {
    let all = instructions
        .iter()
        .filter_map(|i| {
            if visited.contains(i) {
                return None;
            }

            let visited_new = visited
                .iter()
                .cloned()
                .chain(iter::once((*i).clone()))
                .collect_vec();

            match i {
                IsAt(name1, pos, _) if name1 == name => Some(*pos),
                IsFrom(name1, diff, name2, _) if name1 == name => {
                    // println!("Following {i:?}");
                    let p2 = resolve_name(instructions, name2, &visited_new)?;
                    Some(Pos((p2.0 + diff.0), (p2.1 + diff.1)))
                }
                IsFrom(name1, diff, name2, _) if name2 == name => {
                    // println!("Following {i:?}");
                    let p1 = resolve_name(instructions, name1, &visited_new)?;
                    Some(Pos((p1.0 - diff.0), (p1.1 - diff.1)))
                }
                IsBetween(name1, name2, name3, _) if name1 == name => {
                    // println!("Following {i:?}");
                    let p2 = resolve_name(instructions, name2, &visited_new)?;
                    let p3 = resolve_name(instructions, name3, &visited_new)?;
                    Some(Pos((p2.0 + p3.0) / 2, (p2.1 + p3.1) / 2))
                }
                IsBetween(name1, name2, name3, _) if name2 == name => {
                    // println!("Following {i:?}");
                    let p1 = resolve_name(instructions, name1, &visited_new)?;
                    let p3 = resolve_name(instructions, name3, &visited_new)?;
                    Some(Pos((2 * p1.0 - p3.0), (2 * p1.1 - p3.1)))
                }
                IsBetween(name1, name2, name3, _) if name3 == name => {
                    // println!("Following {i:?}");
                    let p1 = resolve_name(instructions, name1, &visited_new)?;
                    let p2 = resolve_name(instructions, name2, &visited_new)?;
                    Some(Pos((2 * p1.0 - p2.0), (2 * p1.1 - p2.1)))
                }
                _ => None,
            }
        })
        .collect_vec();

    match all.len() {
        0 => {
            // dbg!("NONE", &name, &all);
        }
        1 => {
            // dbg!("ONE", &name, &all);
        }
        _ => {
            // dbg!("MORE THAN ONE", &name, &all);
        }
    };

    all.into_iter().next()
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
