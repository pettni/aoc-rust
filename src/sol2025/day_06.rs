use crate::parsing::parse_row_of_x;
use crate::Answer;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Op {
    Plus,
    Times,
}

impl Op {
    fn from_str(data: &str) -> Result<Self, String> {
        match data {
            "+" => Ok(Op::Plus),
            "*" => Ok(Op::Times),
            _ => Err("Invalid".to_string()),
        }
    }

    fn id(self) -> i64 {
        match self {
            Op::Plus => 0,
            Op::Times => 1,
        }
    }

    fn op(self, a: i64, b: i64) -> i64 {
        match self {
            Op::Plus => a + b,
            Op::Times => a * b,
        }
    }
}

type Worksheet = (Vec<Vec<Option<u32>>>, Vec<Op>);

pub fn parse(input: &str) -> Worksheet {
    let mut lines = input.lines().collect::<Vec<_>>();
    let ops = parse_row_of_x(lines.pop().unwrap(), &Op::from_str)
        .unwrap()
        .1;
    let digits = lines
        .iter()
        .map(|line| line.chars().map(|c| c.to_digit(10)).collect())
        .collect();
    (digits, ops)
}

fn number(digits: impl Iterator<Item = u32>) -> Option<i64> {
    digits.map(i64::from).reduce(|n, digit| n * 10 + digit)
}

pub fn part_a((digits, ops): &Worksheet) -> Answer {
    let mut results = ops.iter().map(|op| op.id()).collect::<Vec<_>>();
    for row in digits {
        let numbers = row
            .split(Option::is_none)
            .filter_map(|group| number(group.iter().flatten().copied()));
        for (i, n) in numbers.enumerate() {
            results[i] = ops[i].op(results[i], n);
        }
    }
    Answer::Number(results.iter().sum())
}

pub fn part_b((digits, ops): &Worksheet) -> Answer {
    let w = digits.iter().map(|x| x.len()).max().unwrap();

    let mut ops_idx = 0;
    let mut total_result = 0;
    let mut op_result = ops[ops_idx].id();

    (0..w).for_each(|hidx| {
        let vert_num = number(digits.iter().filter_map(|row| *row.get(hidx)?));
        match vert_num {
            None => {
                total_result += op_result;
                ops_idx += 1;
                op_result = ops[ops_idx].id();
            }
            Some(x) => op_result = ops[ops_idx].op(op_result, x),
        }
    });

    Answer::Number(total_result + op_result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const TEST_INPUT: &str = indoc! {"
        123 328  51 64
         45 64  387 23
          6 98  215 314
        *   +   *   +
    "};

    #[test]
    fn test_part_a() {
        let result = part_a(&parse(TEST_INPUT));
        assert_eq!(result, Answer::Number(4277556));
    }

    #[test]
    fn test_part_b() {
        let result = part_b(&parse(TEST_INPUT));
        assert_eq!(result, Answer::Number(3263827));
    }

    #[test]
    fn test_shared_digits() {
        let worksheet = parse("12  3\n 4 56\n+  *");
        assert_eq!(part_a(&worksheet), Answer::Number(184));
        assert_eq!(part_b(&worksheet), Answer::Number(205));
    }

    #[test]
    #[ignore]
    fn test_real_input() {
        crate::check_real_input(
            2025,
            6,
            Answer::Number(8108520669952),
            Answer::Number(11708563470209),
        );
    }
}
