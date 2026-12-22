use crate::Answer;
use crate::hash::FxCounter;

pub fn parse(input: &str) -> Vec<(i64, usize)> {
    input
        .trim()
        .split("\n")
        .map(|x| str::parse::<i64>(x).unwrap())
        .collect::<FxCounter<i64>>()
        .counts()
}

pub fn part_a(counts: &[(i64, usize)]) -> Answer {
    Answer::Number(counts.iter().take(3).map(|(k, _)| k).product())
}

pub fn part_b(counts: &[(i64, usize)]) -> Answer {
    Answer::Number(counts.iter().rev().take(3).map(|(k, _)| k).product())
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const TEST_INPUT: &str = indoc! {"
        57
        57
        55
        57
        76
        78
        57
        45
        43
        78
        43
        76
        43
        78
        57
        45
        57
        76
        43
        43
        76
    "};

    #[test]
    fn test_part_a() {
        let result = part_a(&parse(TEST_INPUT));
        assert_eq!(result, Answer::Number(186276));
    }

    #[test]
    fn test_part_b() {
        let result = part_b(&parse(TEST_INPUT));
        assert_eq!(result, Answer::Number(193050));
    }

    #[test]
    #[ignore]
    fn test_real_input() {
        crate::check_real_input(2026, 1, Answer::Number(99912526), Answer::Number(544753692));
    }
}
