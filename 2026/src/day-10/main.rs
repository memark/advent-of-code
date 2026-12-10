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
use regex::Regex;

#[allow(unused)]
const INPUT: &str = include_str!("input.txt");

#[allow(unused)]
const EXAMPLE: &str = "
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

fn main() {
    println!("Part 1: {:?}", solve(Part::Part1, INPUT));
    println!("Part 2: {:?}", solve(Part::Part2, INPUT));
}

type Int = isize;

#[allow(unused)]
enum Part {
    Part1,
    Part2,
}

fn solve(part: Part, str: &str) -> Int {
    let regions = str
        .trim()
        .split("\n\n")
        .map(|region| {
            region
                .trim()
                .lines()
                .enumerate()
                .flat_map(|(y, l)| l.char_indices().map(move |(x, c)| ((x, y), c)))
                .map(|(k, v)| (v, (k.0 as isize, k.1 as isize)))
                .into_group_map()
        })
        // .take(1)
        .collect_vec();

    let res = regions
        .into_par_iter()
        .map(|r| solve_region(r, &part))
        .collect::<Vec<_>>();

    res.iter().product()
}

fn solve_region(group_map: HashMap<char, Vec<(Int, Int)>>, part: &Part) -> Int {
    let robots = &group_map[&'@'];
    let shelters = &group_map[&'S'];
    let paths = &group_map[&'.'];
    let crystals = &group_map[&'#'];
    let nbs = [(1_isize, 0_isize), (0, 1), (-1, 0), (0, -1)];

    match part {
        Part::Part1 => {
            let res = robots
                .iter()
                .map(|robot| {
                    bfs(
                        robot,
                        |n| {
                            let candidates = nbs
                                .map(|nb| {
                                    let cand = (nb.0 + n.0, nb.1 + n.1);
                                    if crystals.contains(&cand) { *n } else { cand }
                                })
                                .to_vec();
                            // println!("robot {robot:?} is at ({nx}, {ny}) with neighbors {cds:?}");

                            candidates
                        },
                        |n| shelters.contains(n),
                    )
                })
                .collect_vec();

            res.iter()
                .map(|r| r.as_ref().unwrap().len() as isize - 1)
                .sum::<Int>()
        }
        Part::Part2 => {
            println!("Solving region...");

            let res = bfs(
                robots,
                |nodes| {
                    assert_eq!(nodes.len(), robots.len());

                    let candidates = nbs
                        .map(|nb| {
                            nodes
                                .iter()
                                .map(move |n| {
                                    let cand = (nb.0 + n.0, nb.1 + n.1);
                                    if crystals.contains(&cand) { *n } else { cand }
                                })
                                .collect_vec()
                        })
                        .to_vec();
                    // println!(
                    //     "robots {robots:?} are at ({nodes:?}) with possible moves {candidates:?}"
                    // );

                    candidates
                },
                |nodes| {
                    nodes.iter().sorted().collect_vec() == shelters.iter().sorted().collect_vec()
                },
            );

            (res.unwrap().len() - 1) as isize
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case::part1_example(Part::Part1, EXAMPLE, 48384)]
    #[case::part1_input(Part::Part1, INPUT, 30468096000)]
    #[case::part2_example(Part::Part2, EXAMPLE, 11424)]
    #[case::part2_input(Part::Part2, INPUT, 591847776)]
    fn solves_correctly(#[case] part: Part, #[case] data: &str, #[case] expected: Int) {
        assert_eq!(solve(part, data), expected);
    }
}
