#![allow(unused)]

use itertools::Itertools;

const INPUT: &str = include_str!("input.txt");

const EXAMPLE: &str = "
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

fn main() {
    println!("Part 1: {:?}", solve(Part::Part1, INPUT));
    println!("Part 2: {:?}", solve(Part::Part2, INPUT));
}

enum Part {
    Part1,
    Part2,
}

type Int = i32;

fn solve(part: Part, str: &str) -> Int {
    str.trim()
        .lines()
        .map(|x| x.parse::<Int>().unwrap())
        .counts()
        .into_iter()
        .sorted_by_key(|&(_, v)| match part {
            Part::Part1 => -(v as Int),
            Part::Part2 => v as Int,
        })
        .take(3)
        .map(|(k, _)| k)
        .product()
}

#[cfg(test)]
mod test {
    use super::*;

    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case::part1_example(Part::Part1, EXAMPLE, 186276)]
    #[case::part1_input(Part::Part1, INPUT, 99912526)]
    #[case::part2_example(Part::Part2, EXAMPLE, 193050)]
    #[case::part2_input(Part::Part2, INPUT, 544753692)]
    fn solves_correctly(#[case] part: Part, #[case] data: &str, #[case] expected: Int) {
        assert_eq!(solve(part, data), expected);
    }
}
