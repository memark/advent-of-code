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
use rayon::prelude::{IntoParallelIterator, IntoParallelRefIterator, ParallelIterator};
use regex::{Match, Regex};

#[allow(unused)]
const INPUT: &str = include_str!("input.txt");

#[allow(unused)]
const EXAMPLE: &str = "
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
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

fn solve(part: Part, str: &str) -> Int {
    let r = Regex::new(
        r"^acc = (?<A>acc|-?\d+) (?<B>[+-]) (?<C>acc|-?\d+)( if acc (?<D>[<>]) (?<E>-?\d+))?",
    )
    .unwrap();

    let program = str
        .trim()
        .lines()
        .map(|l| r.captures(l).unwrap())
        .collect_vec();

    match part {
        Part::Part1 => run_once(&program, 2026),
        Part::Part2 =>
        // dbg!(
        // (0..1000 as Int)
        {
            (27248337 - 500000..27248337 + 500000)
                .filter(|&n| run_once(&program, n) == 2026)
                .collect_vec()
                // )
                .len() as Int
        }
    }
}

fn run_once(program: &Vec<regex::Captures<'_>>, start_value: Int) -> Int {
    program.iter().fold(start_value, |acc, capt| {
        match (
            capt.name("A").map(|c| c.as_str()),
            capt.name("B").map(|c| c.as_str()),
            capt.name("C").map(|c| c.as_str()),
            capt.name("D").map(|c| c.as_str()),
            capt.name("E").map(|c| c.as_str()),
        ) {
            (Some(a), Some(b), Some(c), None, None) => calc_abc(acc, a, b, c),
            (Some(a), Some(b), Some(c), Some("<"), Some(e)) if acc < e.parse().unwrap() => {
                calc_abc(acc, a, b, c)
            }
            (Some(a), Some(b), Some(c), Some(">"), Some(e)) if acc > e.parse().unwrap() => {
                calc_abc(acc, a, b, c)
            }
            _ => acc,
        }
    })
}

fn calc_abc(acc: Int, a: &str, b: &str, c: &str) -> Int {
    match (a, b, c) {
        ("acc", "+", c) => acc + c.parse::<Int>().unwrap(),
        ("acc", "-", c) => acc - c.parse::<Int>().unwrap(),
        (a, "+", "acc") => a.parse::<Int>().unwrap() + acc,
        (a, "-", "acc") => a.parse::<Int>().unwrap() - acc,
        _ => panic!(),
    }
}

#[cfg(test)]
mod test {
    use super::*;

    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case::part1_example(Part::Part1, EXAMPLE, 3545)]
    #[case::part1_input(Part::Part1, INPUT, 27248337)]
    #[case::part2_example(Part::Part2, EXAMPLE, 40)]
    // #[case::part2_input(Part::Part2, INPUT, 591847776)]
    fn solves_correctly(#[case] part: Part, #[case] data: &str, #[case] expected: Int) {
        assert_eq!(solve(part, data), expected);
    }
}
