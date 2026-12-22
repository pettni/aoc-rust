use crate::map2d::Map;
use crate::Answer;

fn count_cols(map: &Map<char>) -> Vec<u32> {
    let mut ret = vec![0; map.w];
    for (c, _) in map.iter().filter(|(_, v)| **v == '#') {
        ret[c.x() as usize] += 1;
    }
    ret
}

pub fn parse(input: &str) -> Vec<Map<char>> {
    input
        .trim()
        .split("\n\n")
        .map(|data| Map::<char>::from_lines(data.lines(), &|c| c))
        .collect()
}

pub fn part_a(all: &[Map<char>]) -> Answer {
    let lock_cols = all
        .iter()
        .filter(|m| m[(0, 0)] == '#')
        .map(count_cols)
        .collect::<Vec<_>>();
    let keys_cols = all
        .iter()
        .filter(|m| m[(m.h - 1, 0)] == '#')
        .map(count_cols)
        .collect::<Vec<_>>();

    let mut ret = 0;
    for lock in lock_cols.iter() {
        for key in keys_cols.iter() {
            if lock.iter().zip(key.iter()).all(|(x, y)| x + y <= 7) {
                ret += 1;
            }
        }
    }

    Answer::Number(ret)
}

pub fn part_b(_: &[Map<char>]) -> Answer {
    Answer::default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const TEST_INPUT: &str = indoc! {"
        #####
        .####
        .####
        .####
        .#.#.
        .#...
        .....

        #####
        ##.##
        .#.##
        ...##
        ...#.
        ...#.
        .....

        .....
        #....
        #....
        #...#
        #.#.#
        #.###
        #####

        .....
        .....
        #.#..
        ###..
        ###.#
        ###.#
        #####

        .....
        .....
        .....
        #....
        #.#..
        #.#.#
        #####
    "};

    #[test]
    fn test_part_a() {
        let result = part_a(&parse(TEST_INPUT));
        assert_eq!(result, Answer::Number(3));
    }

    #[test]
    fn test_part_b() {
        let result = part_b(&parse(TEST_INPUT));
        assert_eq!(result, Answer::Unimplemented);
    }

    #[test]
    #[ignore]
    fn test_real_input() {
        crate::check_real_input(2024, 25, Answer::Number(3242), Answer::Unimplemented);
    }
}
