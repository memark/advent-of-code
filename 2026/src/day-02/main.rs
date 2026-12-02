#![allow(unused)]

use itertools::Itertools;

const INPUT: &str = include_str!("input.txt");

const EXAMPLE: &str = "
obbvb
";

fn main() {
    println!("Part 1: {:?}", solve(Part::Part1, EXAMPLE));
    // println!("Part 1: {:?}", solve(Part::Part1, INPUT));
    // println!("Part 2: {:?}", solve(Part::Part2, INPUT));
}

enum Part {
    Part1,
    Part2,
}

type Int = usize;

fn solve(part: Part, str: &str) -> Int {
    match part {
        Part::Part1 => eval_program_new(str),
        Part::Part2 => {
            let hej = str
                .trim()
                .chars()
                .permutations(str.len())
                .map(|x| x.into_iter().collect::<String>());

            hej.map(|x| eval_program_new(&x)).max().unwrap()

            // eval_program(str)
        }
    }
}

const WAYPOINTS: &str = "roygbv";

fn eval_program_new(program: &str) -> Int {
    let waypoints = WAYPOINTS.chars().collect_vec();
    let wp_len = waypoints.len();

    program
        .trim()
        .chars()
        .fold((0, 0), |(wpi, distance), p| {
            assert!(wpi < wp_len);

            let (nwpi, _) = waypoints.iter().find_position(|&&x| x == p).unwrap();
            assert!(nwpi < wp_len);

            let mut to_add = (nwpi - wpi + wp_len) % wp_len;
            dbg!(p, &nwpi);

            to_add = if to_add == 0 { wp_len } else { to_add };
            dbg!(&to_add);

            (nwpi, distance + to_add)
        })
        .1
}

#[cfg(test)]
mod test {
    use super::*;

    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case::part1_example(Part::Part1, "obbvb", 16)]
    #[case::part1_example(Part::Part1, "roygbv", 11)]
    #[case::part1_example(Part::Part1, "vbgyor", 30)]
    #[case::part1_example(Part::Part1, "vvvvvv", 35)]
    #[case::part1_input(Part::Part1, INPUT, 3958)]
    #[case::part2_example(Part::Part2, "rybryb", 32)]
    #[case::part2_example(Part::Part2, "vrvbvg", 33)]
    // #[case::part2_example(Part::Part2, "groovyyoyo", 55)]
    // #[case::part2_example(Part::Part2, "roygbvroygbvroygbv", 103)]
    // #[case::part2_input(Part::Part2, INPUT, 544753692)]
    fn solves_correctly(#[case] part: Part, #[case] data: &str, #[case] expected: Int) {
        assert_eq!(solve(part, data), expected);
    }
}
