use ahash::HashSet;

advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let grid = input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars().enumerate().map(move |(x, c)| match c {
                '#' => Some((x, y)),
                _ => None,
            })
        })
        .flatten();
    let coords = HashSet::from_iter(grid);
    let mut sqcount = 0u64;
    for (px, py) in coords.iter() {
        for (x, y) in coords.iter() {
            if py.abs_diff(*y) == px.abs_diff(*x) && x > px && y > py {
                // Found a positive diagonal, check the other two points
                if coords.contains(&(*x, *py)) && coords.contains(&(*px, *y)) {
                    sqcount += 1;
                }
            }
        }
    }
    Some(sqcount)
}

pub fn part_two(input: &str) -> Option<u64> {
    let grid = input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars().enumerate().map(move |(x, c)| match c {
                '#' => Some((x as isize, y as isize)),
                _ => None,
            })
        })
        .flatten();
    let coords = HashSet::from_iter(grid);
    // dbg!(&coords);
    let mut sqcount = 0u64;
    for (px, py) in coords.iter() {
        for (x, y) in coords.iter() {
            if x > px && y >= py {
                // Found an adjacent leg, check the other two points
                // Perform a counterclockwise walk by computing the next
                // point on the square using the skew between these two possible
                // points to look up the opposite side of the square in the table.
                let dx = x - px;
                let dy = y - py;

                // dbg!(((px, py), (x, y)), dx, dy);
                let c = (x - dy, y + dx);
                let d = (px - dy, py + dx);
                // dbg!(c, d);
                if coords.contains(&c) && coords.contains(&d) {
                    sqcount += 1;
                }
            }
        }
    }
    Some(sqcount)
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
        assert_eq!(part_two(&read_file_part("examples", DAY, 11)), Some(1));
        assert_eq!(part_two(&read_file_part("examples", DAY, 12)), Some(1));
    }
}
