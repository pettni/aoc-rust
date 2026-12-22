use crate::Answer;
use crate::map2d::Map;

pub fn parse(input: &str) -> Map<bool> {
    Map::from_lines(input.trim().lines(), &|x| x == '#')
}

pub fn part_a(map: &Map<bool>) -> Answer {
    let mut res = 0;
    for row in 0..map.h {
        for col in 0..map.w {
            if !map[row][col] {
                continue;
            }
            for delta in 1..(map.h - row).min(map.w - col) {
                if map[row + delta][col] && map[row][col + delta] && map[row + delta][col + delta] {
                    res += 1;
                }
            }
        }
    }

    Answer::Number(res)
}

pub fn part_b(map: &Map<bool>) -> Answer {
    let mut res = 0;
    for row in 0..map.h {
        for col in 0..map.w {
            if !map[row][col] {
                continue;
            }
            for drow in 1..(map.h - row) {
                let dcol_min = (row + drow + 1).saturating_sub(map.h);
                let dcol_max = (map.w - col)
                    .min(row + 1)
                    .min(map.w.saturating_sub(col + drow));
                for dcol in dcol_min..dcol_max {
                    if map[row + drow][col + dcol]
                        && map[row + drow - dcol][col + dcol + drow]
                        && map[row - dcol][col + drow]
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
        assert_eq!(part_a(&parse(TEST_INPUT1)), Answer::Number(1));
        assert_eq!(part_a(&parse(TEST_INPUT2)), Answer::Number(2));
        assert_eq!(part_a(&parse(TEST_INPUT3)), Answer::Number(5));
        assert_eq!(part_a(&parse(TEST_INPUT4)), Answer::Number(30));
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
        assert_eq!(part_b(&parse(TEST_INPUT5)), Answer::Number(1));
        assert_eq!(part_b(&parse(TEST_INPUT6)), Answer::Number(6));
        assert_eq!(part_b(&parse(TEST_INPUT7)), Answer::Number(6));
        assert_eq!(part_b(&parse(TEST_INPUT8)), Answer::Number(5));
        assert_eq!(part_b(&parse(TEST_INPUT9)), Answer::Number(196));
    }

    #[test]
    #[ignore]
    fn test_real_input() {
        crate::check_real_input(2026, 3, Answer::Number(405), Answer::Number(2433));
    }
}
