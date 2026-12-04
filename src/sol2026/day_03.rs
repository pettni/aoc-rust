use crate::Answer;

fn parse(input: &str) -> Vec<Vec<bool>> {
    input
        .trim()
        .lines()
        .map(|x| x.trim().chars().map(|x| x == '#').collect())
        .collect()
}

pub fn part_a(input: &str) -> Answer {
    let map = parse(input);
    let rows = map.len();
    let cols = map[0].len();

    let mut res = 0;
    for row in 0..rows {
        for col in 0..cols {
            if !map[row][col] {
                continue;
            }
            for delta in 1..(rows - row).min(cols - col) {
                if map[row + delta][col] && map[row][col + delta] && map[row + delta][col + delta] {
                    res += 1;
                }
            }
        }
    }

    Answer::Number(res)
}

pub fn part_b(input: &str) -> Answer {
    let map = parse(input);
    let rows = map.len() as i64;
    let cols = map[0].len() as i64;

    let is_valid = |i, j| i >= 0 && j >= 0 && i < rows && j < cols && map[i as usize][j as usize];

    let mut res = 0;
    for row in 0..rows {
        for col in 0..cols {
            if !is_valid(row, col) {
                continue;
            }
            for drow in 1..(rows - row) {
                for dcol in 0..(cols - col) {
                    if is_valid(row + drow, col + dcol)
                        && is_valid(row + drow - dcol, col + dcol + drow)
                        && is_valid(row - dcol, col + drow)
                    {
                        res += 1;
                    }
                }
            }
        }
    }

    Answer::Number(res)
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const TEST_INPUT1: &str = indoc! {"
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#
    "};

    const TEST_INPUT2: &str = indoc! {"
        #...#..
        .......
        ..#...#
        .......
        #...#..
        .......
        ..#...#
    "};

    const TEST_INPUT3: &str = indoc! {"
        #.#.#
        .....
        #.#.#
        .....
        #.#.#
    "};

    const TEST_INPUT4: &str = indoc! {"
        #####
        #####
        #####
        #####
        #####
    "};

    #[test]
    fn test_part_a() {
        assert_eq!(part_a(TEST_INPUT1), Answer::Number(1));
        assert_eq!(part_a(TEST_INPUT2), Answer::Number(2));
        assert_eq!(part_a(TEST_INPUT3), Answer::Number(5));
        assert_eq!(part_a(TEST_INPUT4), Answer::Number(30));
    }

    const TEST_INPUT5: &str = indoc! {"
        ....#..
        .......
        #......
        .......
        ......#
        .......
        ..#....
    "};

    const TEST_INPUT6: &str = indoc! {"
        ..#....
        ....#..
        .#....#
        ...#...
        #....#.
        ..#....
        ....#..
    "};

    const TEST_INPUT7: &str = indoc! {"
        #..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#
    "};

    const TEST_INPUT8: &str = indoc! {"
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#
    "};

    const TEST_INPUT9: &str = indoc! {"
        #######
        #######
        #######
        #######
        #######
        #######
        #######
    "};

    #[test]
    fn test_part_b() {
        assert_eq!(part_b(TEST_INPUT5), Answer::Number(1));
        assert_eq!(part_b(TEST_INPUT6), Answer::Number(6));
        assert_eq!(part_b(TEST_INPUT7), Answer::Number(6));
        assert_eq!(part_b(TEST_INPUT8), Answer::Number(5));
        assert_eq!(part_b(TEST_INPUT9), Answer::Number(196));
    }
}
