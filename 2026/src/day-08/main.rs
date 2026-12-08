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

#[allow(unused)]
const INPUT: &str = include_str!("input.txt");

#[allow(unused)]
const EXAMPLE: &str = "
Seed: abcde
Password start: 60
Password length: 8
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

fn solve(part: Part, str: &str) -> String {
    let values = str
        .trim()
        .lines()
        .map(|l| l.rsplit_once(' ').unwrap().1)
        .collect_vec();
    let seed = values[0];
    let start = values[1].parse::<Int>().unwrap() + 100000000000000;
    let length = values[2].parse::<Int>().unwrap();

    let mut wip = seed.chars().collect_vec();

    for i in 1.. {
        let mut copy = wip[i - 1..i - 1 + i].iter().copied().rev().collect_vec();
        wip.append(&mut copy);

        // dbg!(wip.iter().collect::<String>());

        dbg!(start);
        let wip_l = wip.len();
        dbg!(wip_l);

        if wip.len() >= start + length {
            break;
        }
    }

    wip[start - 1..start - 1 + length]
        .iter()
        .collect::<String>()
}

#[cfg(test)]
mod test {
    use super::*;

    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case::part1_example(Part::Part1, EXAMPLE, "dceacbed")]
    // #[case::part1_input(Part::Part1, INPUT, "17123,16607")]
    // #[case::part2_example(Part::Part2, EXAMPLE, "")]
    // #[case::part2_input(Part::Part2, INPUT, "")]
    fn solves_correctly(#[case] part: Part, #[case] data: &str, #[case] expected: &str) {
        assert_eq!(solve(part, data), expected);
    }
}
