#![allow(unused, clippy::needless_return, clippy::ptr_arg)]

use itertools::Itertools;
use pathfinding::prelude::count_paths;
use std::collections::HashSet;
use std::hash::Hash;

const INPUT: &str = include_str!("input.txt");

const EXAMPLE: &str = "
[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}
";

// However, the fewest button presses required is 2. One way to do this is by pressing the last two buttons ((0,2) and (0,1)) once each.

// One way to achieve this is by pressing the last three buttons ((0,4), (0,1,2), and (1,2,3,4)) once each.

// The fewest presses required to correctly configure it is 2; one way to do this is by pressing buttons (0,3,4) and (0,1,2,4,5) once each.

// So, the fewest button presses required to correctly configure the indicator lights on all of the machines is 2 + 3 + 2 = 7.

type Int = usize;

fn main() {
    println!("Part 1: {:?}", solve(Part::Part1, INPUT));
    // println!("Part 2: {:?}", solve(Part::Part2, EXAMPLE));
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

fn solve(part: Part, str: &str) -> Int {
    // match part {
    //     Part::Part1 => 0,
    //     Part::Part2 => 0,
    // }

    let groups = str
        .trim()
        .lines()
        .map(|l| {
            l.split_once(' ')
                .map(|(start, rest)| {
                    rest.rsplit_once(' ')
                        .map(|(mid, end)| (start, mid, end))
                        .unwrap()
                })
                .unwrap()
        })
        .collect_vec();
    dbg!(&groups);

    let parsed = groups
        .iter()
        .map(|(start, mid, _)| {
            (
                start
                    .trim_matches(['[', ']'])
                    .chars()
                    .map(|c| c == '#')
                    .collect_vec(),
                mid.split(' ')
                    .map(|s| {
                        s.trim_matches(['(', ')'])
                            .split(',')
                            .map(|n| n.parse::<Int>().unwrap())
                            .collect_vec()
                    })
                    .collect_vec(),
            )
        })
        .collect_vec();

    const MAX: usize = 20;

    let res = parsed
        .iter()
        .map(|p| {
            (1..=MAX)
                .flat_map(|k| p.1.iter().combinations_with_replacement(k))
                // .find(|&seq| eval_seq_for_lights(p.0.len(), &seq) == p.0)
                .find(|seq| true)
                .unwrap()
        })
        .collect_vec();

    for r in &res {
        println!("{:?}", &r);
        println!("{:?}", &r.len());
    }

    res.iter().map(|r| r.len()).sum()
}

fn eval_seq_for_lights(num_lights: Int, seq: &Vec<Vec<Int>>) -> Vec<bool> {
    seq.iter()
        .fold(vec![false; num_lights], |machine, buttons| {
            machine
                .iter()
                .enumerate()
                .map(
                    |(light, &val)| {
                        if buttons.contains(&light) {
                            !val
                        } else {
                            val
                        }
                    },
                )
                .collect_vec()
        })
}

#[cfg(test)]
mod test {
    use super::*;

    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case::part1_example(Part::Part1, EXAMPLE, 7)]
    #[case::part1_input(Part::Part1, INPUT, 457)]
    // #[case::part2_example(Part::Part2, EXAMPLE, 24)]
    // #[case::part2_input(Part::Part2, INPUT, )]
    fn solves_correctly(#[case] part: Part, #[case] data: &str, #[case] expected: Int) {
        assert_eq!(solve(part, data), expected);
    }
    #[rstest]
    #[case(2, &vec![vec![0], vec![0, 1]], vec![true,true])]
    #[case(2, &vec![vec![1], vec![0, 1]], vec![true,true])]
    fn test_eval_seq_for_lights(
        #[case] num_lights: Int,
        #[case] seq: &Vec<Vec<Int>>,
        #[case] expected: Vec<bool>,
    ) {
        assert_eq!(eval_seq_for_lights(num_lights, seq), expected);
    }

    // println!("{:?}", eval_seq_for_lights(2, &vec![vec![1], vec![0, 1]]));
}
