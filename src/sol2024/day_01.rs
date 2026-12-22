use crate::hash::{FxHashMap, FxHashMapBuilder};
use crate::parsing::parse_rows_of_ints;
use crate::Answer;

pub fn parse(input: &str) -> Vec<Vec<i64>> {
    parse_rows_of_ints(input).unwrap().1
}

pub fn part_a(data: &[Vec<i64>]) -> Answer {
    let mut col1: Vec<i64> = data.iter().map(|v| v[0]).collect();
    let mut col2: Vec<i64> = data.iter().map(|v| v[1]).collect();
    col1.sort();
    col2.sort();

    let answer = col1.iter().zip(col2).map(|(x, y)| (x - y).abs()).sum();

    Answer::Number(answer)
}

pub fn part_b(data: &[Vec<i64>]) -> Answer {
    let mut counter: FxHashMap<i64, i64> = FxHashMap::with_capacity(1_000);
    for x in data.iter().map(|v| v[1]) {
        let val = counter.entry(x).or_insert(0);
        *val += 1;
    }

    let mut result = 0;
    for x in data.iter().map(|v| v[0]) {
        let maybe_count = counter.get(&x);
        if maybe_count.is_some() {
            result += x * maybe_count.unwrap();
        }
    }
    Answer::Number(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const TEST_INPUT: &str = indoc! {"
        3   4
        4   3
        2   5
        1   3
        3   9
        3   3
    "};

    #[test]
    fn test_part_a() {
        let result = part_a(&parse(TEST_INPUT));
        assert_eq!(result, Answer::Number(11));
    }

    #[test]
    fn test_part_b() {
        let result = part_b(&parse(TEST_INPUT));
        assert_eq!(result, Answer::Number(31));
    }

    #[test]
    #[ignore]
    fn test_real_input() {
        crate::check_real_input(2024, 1, Answer::Number(1590491), Answer::Number(22588371));
    }
}
