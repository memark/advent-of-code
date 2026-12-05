use core::panic;
use itertools::{
    FoldWhile::{Continue, Done},
    Itertools,
};
use pathfinding::prelude::bfs_reach;

#[allow(unused)]
const INPUT: &str = include_str!("input.txt");

#[allow(unused)]
const EXAMPLE: &str = "
[9] [*9] [/2] [1->9] [oct] [bksp]
";

fn main() {
    println!("Part 1: {:?}", solve(Part::Part1, INPUT));
    println!("Part 2: {:?}", solve(Part::Part2, INPUT));
}

type Int = usize;

#[derive(Debug)]
enum Button {
    Append(Int),
    Multiply(Int),
    Divide(Int),
    Replace(Int, Int),
    Octal,
    Backspace,
}

impl Button {
    fn apply(&self, value: Int) -> Int {
        match self {
            Self::Append(a) => value * 10 + a,
            Self::Multiply(a) => value * a,
            Self::Divide(a) => value / a,
            Self::Replace(a, b) => value
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Self::Octal => format!("{value:o}").parse().unwrap(),
            Self::Backspace => value / 10,
        }
    }
}

fn parse_button_sequence(seq: &str) -> Vec<Button> {
    use Button::*;

    match seq {
        "[9] [*9] [/2] [1->9] [oct] [bksp]" => {
            vec![
                Append(9),
                Multiply(9),
                Divide(2),
                Replace(1, 9),
                Octal,
                Backspace,
            ]
        }
        "[bksp] [9] [oct] [*6] [8] [/2] [*7] [1->9] [0->5]" => vec![
            Backspace,
            Append(9),
            Octal,
            Multiply(6),
            Append(8),
            Divide(2),
            Multiply(7),
            Replace(1, 9),
            Replace(0, 5),
        ],
        _ => panic!(),
    }
}

enum Part {
    Part1,
    Part2,
}

fn solve(part: Part, str: &str) -> Int {
    let buttons = parse_button_sequence(str.trim());

    match part {
        Part::Part1 => (0..=3)
            .flat_map(|n| {
                buttons
                    .iter()
                    .cycle()
                    .take(buttons.len() * n)
                    .permutations(n)
            })
            .map(|c| c.iter().fold(0, |acc, el| el.apply(acc)))
            .unique()
            .sum(),
        Part::Part2 => bfs_reach(0 as Int, |node| {
            buttons
                .iter()
                .filter_map(|b| {
                    let res = b.apply(*node);
                    if res > 9999 { None } else { Some(res) }
                })
                .collect_vec()
        })
        .unique()
        .sum::<Int>(),
    }
}

#[cfg(test)]
mod test {
    use super::*;

    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case::part1_example(Part::Part1, EXAMPLE, 4268)]
    #[case::part1_input(Part::Part1, INPUT, 27059)]
    #[case::part2_example(Part::Part2, EXAMPLE, 35332647)]
    #[case::part2_input(Part::Part2, INPUT, 41879145)]
    fn solves_correctly(#[case] part: Part, #[case] data: &str, #[case] expected: Int) {
        assert_eq!(solve(part, data), expected);
    }
}
