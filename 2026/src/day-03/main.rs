#![allow(unused)]

use itertools::Itertools;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

const INPUT: &str = include_str!("input.txt");

const EXAMPLE: &str = "
#.###
.##.#
##.##
.#.#.
.##.#
";

fn main() {
    // println!("Part 1: {:?}", solve(Part::Part1, INPUT));
    println!("Part 2: {:?}", solve(Part::Part2, INPUT));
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
        .flat_map(|(y, l)| l.chars().enumerate().map(move |(x, c)| ((x, y), c)))
        .filter(|&(_, c)| c == '#')
        .map(|((x, y), _)| (x, y))
        .collect_hashset();

    let c = squares
        .iter()
        .array_combinations::<2>()
        // .sorted_by_key(|&[&(x1, y1), &(x2, y2)]| (x1, y1, x2, y2))
        .filter(|&[&(x1, y1), &(x2, y2)]| {
            if x1 == x2 || y1 == y2 {
                // return false;
            }
            if (x1).abs_diff(x2) != y1.abs_diff(y2) {
                // return false;
            }

            let n = squares
                .iter()
                .array_combinations::<2>()
                // .sorted_by_key(|&[&(mx1, my1), &(mx2, my2)]| (mx1, my1, mx2, my2))
                .filter(|&[&(mx1, my1), &(mx2, my2)]| {
                    let s1 = dist_sq(x1, y1, mx1, my1);
                    let s2 = dist_sq(mx1, my1, x2, y2);
                    let s3 = dist_sq(x2, y2, mx2, my2);
                    let s4 = dist_sq(mx2, my2, x1, y1);
                    let sides_eq = s1 == s2 && s2 == s3 && s3 == s4;

                    let d1 = dist_sq(x1, y1, x2, y2);
                    let d2 = dist_sq(mx1, my1, mx2, my2);
                    let diags_eq = d1 == d2;

                    sides_eq && diags_eq
                });
            // .collect_vec();

            // if (x1, y1, x2, y2) == (2, 0, 4, 6) {
            //     dbg!((x1, y1), (x2, y2), &n);
            // }

            n.count() == 1
        });
    // .map(|a| (*a[0], *a[1]))
    // .sorted()
    // .collect_vec();

    c.count() / 2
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

fn dist_sq(x1: Int, y1: Int, x2: Int, y2: Int) -> Int {
    let xd = (x1 as isize - x2 as isize).pow(2);
    let yd = (y1 as isize - y2 as isize).pow(2);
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
    // 1
    #[case::part2_input(
        Part::Part2,
        "
        #...#
        .....
        .....
        .....
        #...#
        ",
        1
    )]
    #[case::part2_input(
        Part::Part2,
        "
        .#...
        ....#
        .....
        #....
        ...#.
        ",
        1
    )]
    #[case::part2_input(
        Part::Part2,
        "
        ..#..
        .....
        #...#
        .....
        ..#.. 
        ",
        1
    )]
    #[case::part2_input(
        Part::Part2,
        "
        ....#..
        .......
        #......
        .......
        ......#
        .......
        ..#....
        ",
        1
    )]
    // 6
    #[case::part2_input(
        Part::Part2,
        "
        #..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#
        ",
        6
    )]
    #[case::part2_input(
        Part::Part2,
        "
        ..#....
        ....#..
        .#....#
        ...#...
        #....#.
        ..#....
        ....#..
        ",
        6
    )]
    // 5
    #[case::part2_input(
        Part::Part2,
        "
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#
        ",
        5
    )]
    // 196
    #[case::part2_input(
        Part::Part2,
        "
        #######
        #######
        #######
        #######
        #######
        #######
        #######
        ",
        196
    )]

    fn solves_correctly(#[case] part: Part, #[case] data: &str, #[case] expected: Int) {
        assert_eq!(solve(part, data), expected);
    }
}
