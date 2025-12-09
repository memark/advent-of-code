#![allow(unused, clippy::needless_return)]

use itertools::Itertools;
use pathfinding::prelude::count_paths;
use std::collections::HashSet;
use std::hash::Hash;

const INPUT: &str = include_str!("input.txt");

type Int = i64;

const EXAMPLE: &str = "
7,1
11,1
11,7
9,7
9,5
2,5
2,3
7,3
";

fn main() {
    // println!("Part 1: {:?}", solve(Part::Part1, INPUT));
    println!("Part 2: {:?}", solve(Part::Part2, EXAMPLE));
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

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Copy)]
struct Pos(Int, Int);

impl Pos {
    fn new((a, b): (Int, Int)) -> Self {
        Self(a, b)
    }

    fn area_with(&self, other: Self) -> Int {
        ((self.0 - other.0).abs() + 1) * ((self.1 - other.1).abs() + 1)
    }
}

fn solve(part: Part, str: &str) -> Int {
    let tiles = str
        .trim()
        .lines()
        .map(|l| {
            l.split(',')
                .map(|v| v.parse::<Int>().unwrap())
                .collect_tuple::<(_, _)>()
                .map(Pos::new)
                .unwrap()
        })
        .collect_vec();

    let num_duplicates = tiles.len() - tiles.iter().unique().count();
    assert_eq!(num_duplicates, 0);

    match part {
        Part::Part1 => {
            let pairs = tiles
                .iter()
                .cloned()
                .tuple_combinations::<(_, _)>()
                .map(|(t1, t2)| t1.area_with(t2))
                .sorted()
                .collect_vec();

            *pairs.last().unwrap()
        }
        Part::Part2 => {
            // Del två då
            // Hitta ett sätt att beskriva alla röda och gröna tiles
            // Hitta par
            // Kolla om alla ingående tiles ingår i mängden (kan finnas kilar)

            // Alla punkter är unika!

            // Det kan ändå vara vettigt att börja med paret med störst area
            let pairs = tiles
                .iter()
                .cloned()
                .tuple_combinations::<(_, _)>()
                .collect_vec();

            let pairs_with_distance = pairs
                .iter()
                .map(|(t1, t2)| ((t1, t2), t1.area_with(*t2)))
                .sorted_by_key(|(_, area)| *area)
                .collect_vec();

            // För varje par
            let hej = pairs_with_distance
                .iter()
                .filter(|((p1, p2), _)| {
                    // Om punkter finns inne i paret => paret ogiltigt
                    let (px_min, px_max) = (p1.0.min(p2.0), p1.0.max(p2.0));
                    let (py_min, py_max) = (p1.1.min(p2.1), p1.1.max(p2.1));

                    let fail1 = tiles
                        .iter()
                        // +-1 för att kanterna inte ska räknas med
                        .any(|t| {
                            ((px_min + 1)..=(px_max - 1)).contains(&t.0)
                                && ((py_min + 1)..=(py_max - 1)).contains(&t.1)
                        });
                    if fail1 {
                        return false;
                    }

                    // Om punkter finns på parets linje => ..? (skit i den)

                    // Om en linje mellan punkter skär genom området => paret ogiltigt
                    // Med andra ord
                    // Om det finns ett par som skär genom området => paret ogiltigt

                    // let fail2 = pairs.iter().any(|(q1, q2)| {

                    // NEJ, det är inte paren jag ska titta på här,
                    // utan de punkter som följer på varandra förstås!
                    let fail2 = tiles.iter().circular_tuple_windows().any(|(q1, q2)| {
                        let (qx_min, qx_max) = (q1.0.min(q2.0), q1.0.max(q2.0));
                        let (qy_min, qy_max) = (q1.1.min(q2.1), q1.1.max(q2.1));

                        // 2,5
                        // 9,5

                        let debug = *q2 == Pos(2, 5) && *q1 == Pos(9, 5);

                        // if *q1 == Pos(2, 5) && *q2 == Pos(9, 5) {
                        //     dbg!("HEJ A");
                        // }
                        if debug {
                            dbg!(qx_min, qx_max, qy_min, qy_max);
                        }

                        if q1.0 == q2.0 {
                            if debug {
                                dbg!("y-linje");
                            }
                            qy_min < py_min && qy_max > py_max
                        } else {
                            if debug {
                                dbg!("x-linje");
                            }
                            qx_min <= px_min && qx_max >= px_max
                            // Kanske att bara en får ligga på linjen..? Nä, i diagrammet gör ju båda det.
                            // Bryt ut till egen funktion och enhetstesta..?
                        }
                    });
                    if fail2 {
                        return false;
                    }

                    true
                })
                .collect_vec();
            // dbg!(&hej);
            dbg!(hej.len());

            //
            0
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case::part1_example(Part::Part1, EXAMPLE, 50)]
    #[case::part1_input(Part::Part1, INPUT, 4743645488)]
    #[case::part2_example(Part::Part2, EXAMPLE, 24)]
    // #[case::part2_input(Part::Part2, INPUT, )]
    fn solves_correctly(#[case] part: Part, #[case] data: &str, #[case] expected: Int) {
        assert_eq!(solve(part, data), expected);
    }
}
