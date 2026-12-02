#![allow(unused)]

use itertools::Itertools;

const INPUT: &str = include_str!("input.txt");

const EXAMPLE: &str = "
obbvb
";

fn main() {
    println!("Part 1: {:?}", solve(Part::Part1, INPUT));
    // println!("Part 2: {:?}", solve(Part::Part2, INPUT));
}

enum Part {
    Part1,
    Part2,
}

type Int = usize;

fn solve(part: Part, str: &str) -> Int {
    let chars = "roygbv".chars().collect_vec();
    let len = chars.len();
    let wps = chars.into_iter().cycle().take(10000).collect_vec();
    dbg!(&wps);

    let hej = str.trim().chars();
    dbg!(&hej);

    hej.fold((0, 0), |(wpi, distance), p| {
        dbg!(&(wpi, distance));

        let rem = &wps[wpi..];
        let mut nwpi = rem.iter().find_position(|&&x| x == p).unwrap().0;
        dbg!(&nwpi);

        if nwpi == 0 {
            nwpi = len;
        }
        dbg!(&nwpi);

        (wpi + nwpi, distance + nwpi)
    })
    .1
}

#[cfg(test)]
mod test {
    use super::*;

    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case::part1_example(Part::Part1, EXAMPLE, 16)]
    #[case::part1_example(Part::Part1, "roygbv", 11)]
    #[case::part1_example(Part::Part1, "vbgyor", 30)]
    #[case::part1_example(Part::Part1, "vvvvvv", 35)]
    // #[case::part1_input(Part::Part1, INPUT, 99912526)]
    // #[case::part2_example(Part::Part2, EXAMPLE, 193050)]
    // #[case::part2_input(Part::Part2, INPUT, 544753692)]
    fn solves_correctly(#[case] part: Part, #[case] data: &str, #[case] expected: Int) {
        assert_eq!(solve(part, data), expected);
    }
}
