advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {
    let chars = input.chars().map(|c| match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Invalid char in input"),
    });
    let mut current: i32 = 0;
    let mut acc: i32 = 0;
    for next in chars {
        let dist = match next == current {
            false => (next - current).rem_euclid(6),
            true => 6,
        };
        current = next;
        acc += dist;
    }
    Some(acc as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut chars = input
        .chars()
        .map(|c| match c {
            'r' => 6,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("Invalid char in input"),
        })
        .collect::<Vec<_>>();
    chars.sort();
    let mut current: i32 = 6;
    let mut acc: i32 = 0;
    for next in chars.into_iter().rev() {
        let dist = match next == current {
            true => 6,
            false => (next - current).rem_euclid(6),
        };
        current = next;
        acc += dist;
    }
    Some(acc as u64)
}

#[cfg(test)]
mod tests_02 {
    use super::*;

    #[test]
    fn test_part_one_1() {
        assert_eq!(
            part_one(&advent_of_code::template::read_file_part(
                "examples", DAY, 1,
            )),
            Some(11)
        );
    }

    #[test]
    fn test_part_one_2() {
        assert_eq!(
            part_one(&advent_of_code::template::read_file_part(
                "examples", DAY, 2,
            )),
            Some(30)
        );
    }

    #[test]
    fn test_part_one_3() {
        assert_eq!(
            part_one(&advent_of_code::template::read_file_part(
                "examples", DAY, 3,
            )),
            Some(35)
        );
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 4,
        ));
        assert_eq!(result, Some(32));
    }
}
