#![allow(unused)]

use itertools::Itertools;
use rayon::prelude::{
    IntoParallelIterator as _, IntoParallelRefIterator, ParallelIterator, ParallelString,
};
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

const INPUT: &str = include_str!("input.txt");

const EXAMPLE: &str = "
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

fn main() {
    println!("Part 1: {:?}", solve(Part::Part1, INPUT));
    // println!("Part 2: {:?}", solve(Part::Part2, EXAMPLE));
}

enum Part {
    Part1,
    Part2,
}

type Int = usize;

fn solve(part: Part, str: &str) -> Int {
    str.trim().lines().map(solve_barcode).sum()

    // type Key = &'static str;
    // type Value = Int;

    // let items = str.trim().lines().collect_vec();

    // let unique = items.iter().collect_hashset();
    // // dbg!(&unique.len());

    // let cache = unique
    //     .into_iter()
    //     .enumerate()
    //     .collect_vec()
    //     .into_par_iter()
    //     .map(|k| {
    //         ({
    //             // dbg!(&k.0, &k.1);
    //             (k.1, solve_barcode(k.1))
    //         })
    //     })
    //     .collect::<HashMap<_, _>>();

    // let results = items.par_iter().map(|i| &cache[i]).collect::<Vec<_>>();

    // results.iter().map(|x| **x).sum::<Int>()
}

const COLORS: &str = "roygbv";

fn solve_barcode(barcode: &str) -> Int {
    let barcode_regex = Regex::new(&barcode.replace("?", ".")).unwrap();

    (1..=barcode.len())
        .filter_map(|l| {
            let s = barcode.chars().take(l).collect::<String>();

            explode(&s)
                .iter()
                .map(|cd| cd.iter().cycle().take(barcode.len()).collect::<String>())
                .filter_map(|cd| match barcode_regex.is_match(&cd) {
                    true => Some((barcode, l, cd.clone())),
                    false => None,
                })
                .next()
        })
        .map(|x| x.1)
        .min()
        .unwrap()
}

fn explode(program: &str) -> Vec<Vec<char>> {
    let s = program.chars().collect_vec();

    let mut cds: Vec<Vec<char>> = vec![s.to_vec()];

    for pos in 0..s.len() {
        cds = cds
            .iter()
            .flat_map(|cd| explode_one_pos(cd, pos))
            .collect_vec();
    }
    cds
}

fn explode_one_pos(s: &[char], pos: usize) -> Vec<Vec<char>> {
    if s[pos] == '?' {
        COLORS
            .chars()
            .map(|c| {
                let mut t = s.to_vec();
                t[pos] = c;
                t
            })
            .collect_vec()
    } else {
        vec![s.to_vec()]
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
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??", 4)]
    #[case("??b?????", 1)]
    #[case("???", 1)]
    fn solves_barcodes(#[case] data: &str, #[case] expected: Int) {
        assert_eq!(solve_barcode(data), expected);
    }

    #[rstest]
    #[case::part1_example(Part::Part1, EXAMPLE, 16)]
    #[case::part1_input(Part::Part1, INPUT, 7993)]
    fn solves_correctly(#[case] part: Part, #[case] data: &str, #[case] expected: Int) {
        assert_eq!(solve(part, data), expected);
    }
}
