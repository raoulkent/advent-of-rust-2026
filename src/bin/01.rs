advent_of_code::solution!(1);

use aoc_parse::{parser, prelude::*};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn parse(input: &str) -> Option<Vec<i64>> {
    let parser = parser!(lines(i64));
    parser.parse(input).ok()
}

#[derive(Eq, Ord, PartialEq, PartialOrd)]
struct FreqVal {
    freq: u64,
    val: i64,
}

#[must_use]
pub fn part_one(input: &str) -> Option<u64> {
    let lines = parse(input)?;

    let mut heap = lines
        .iter()
        .fold(std::collections::HashMap::new(), |mut acc, &x| {
            *acc.entry(x).or_insert(0) += 1;
            acc
        })
        .into_iter()
        .map(|(k, v)| FreqVal { freq: v, val: k })
        .collect::<std::collections::BinaryHeap<_>>();

    let product = (0..3)
        .map(|_| heap.pop().map(|f| f.val))
        .product::<Option<i64>>()?;

    product.try_into().ok()
}

// Now we will be doing the same, but picking the 3 least frequent numbers instead of the 3 most
// frequent numbers. We can do this by using a min-heap instead of a max-heap.
#[must_use]
pub fn part_two(input: &str) -> Option<u64> {
    let lines = parse(input)?;

    let mut heap: BinaryHeap<Reverse<FreqVal>> = lines
        .iter()
        .fold(std::collections::HashMap::new(), |mut acc, &x| {
            *acc.entry(x).or_insert(0) += 1;
            acc
        })
        .into_iter()
        .map(|(k, v)| Reverse(FreqVal { freq: v, val: k }))
        .collect();

    let product = (0..3)
        .map(|_| heap.pop().map(|f| f.0.val))
        .product::<Option<i64>>()?;

    product.try_into().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186_276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193_050));
    }
}
