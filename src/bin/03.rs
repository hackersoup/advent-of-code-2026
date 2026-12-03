advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    None
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests_03 {
    use super::*;
    use advent_of_code::template::read_file_part;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(&read_file_part("examples", DAY, 1)), Some(1));
        assert_eq!(part_one(&read_file_part("examples", DAY, 2)), Some(1));
        assert_eq!(part_one(&read_file_part("examples", DAY, 3)), Some(1));
        assert_eq!(part_one(&read_file_part("examples", DAY, 4)), Some(1));
        assert_eq!(part_one(&read_file_part("examples", DAY, 5)), Some(2));
        assert_eq!(part_one(&read_file_part("examples", DAY, 6)), Some(2));
        assert_eq!(part_one(&read_file_part("examples", DAY, 7)), Some(2));
        assert_eq!(part_one(&read_file_part("examples", DAY, 8)), Some(2));
        assert_eq!(part_one(&read_file_part("examples", DAY, 9)), Some(5));
        assert_eq!(part_one(&read_file_part("examples", DAY, 10)), Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
