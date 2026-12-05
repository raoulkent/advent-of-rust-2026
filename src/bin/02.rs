advent_of_code::solution!(2);

use aoc_parse::{parser, prelude::*};
use std::iter::once;

#[derive(Clone, Copy, PartialEq)] // Copy for `as`/deref, PartialEq for ==
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}
use Color::{Blue, Green, Orange, Red, Violet, Yellow};

// forward distance in the 6-cycle, range 1..=6 (same colour -> 6)
const fn dist(a: Color, b: Color) -> u64 {
    ((b as usize + 5 - a as usize) % 6 + 1) as u64
}

fn parse(input: &str) -> Option<Vec<Color>> {
    parser!(line({
        'r' => Red, 'o' => Orange, 'y' => Yellow,
        'g' => Green, 'b' => Blue, 'v' => Violet,
    }+))
    .parse(input)
    .ok()
}

#[must_use]
pub fn part_one(input: &str) -> Option<u64> {
    let cs = parse(input)?;

    Some(
        once(&Red)
            .chain(&cs)
            .zip(&cs)
            .map(|(&a, &b)| dist(a, b))
            .sum(),
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
