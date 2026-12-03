use ahash::RandomState;
use std::collections::HashMap;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let mut histogram = HashMap::<usize, usize, RandomState>::default();
    for line in input.lines() {
        let num = str::parse::<usize>(line).ok()?;
        *histogram.entry(num).or_insert(0) += 1;
    }
    // dbg!(&histogram);
    let mut values = histogram.into_iter().collect::<Vec<(usize, usize)>>();
    values.sort_by_key(|l| std::cmp::Reverse(l.1));
    // dbg!(&values);
    let x = values
        .iter()
        .take(3)
        .map(|(l, _r)| l)
        .product::<usize>()
        .try_into()
        .ok()?;
    Some(x)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut histogram = HashMap::<usize, usize>::new();
    for line in input.lines() {
        let num = str::parse::<usize>(line).ok()?;
        *histogram.entry(num).or_insert(0) += 1;
    }
    // dbg!(&histogram);
    let mut values = histogram.into_iter().collect::<Vec<(usize, usize)>>();
    values.sort_by_key(|l| l.1);
    // dbg!(&values);
    let x = values
        .iter()
        .take(3)
        .map(|(l, _r)| l)
        .product::<usize>()
        .try_into()
        .ok()?;
    Some(x)
}

#[cfg(test)]
mod tests_01 {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
