use std::collections::VecDeque;

use crate::Answer;
use crate::hash::{FxHashSet, FxHashSetBuilder};
use crate::parsing::parse_integer;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::space1,
    combinator::map,
    multi::separated_list1,
    sequence::{delimited, preceded, separated_pair},
};

#[derive(Debug, PartialEq, Clone)]
pub enum Button {
    Append(i64),
    Multiply(i64),
    Divide(i64),
    Replace { from: i64, to: i64 },
    Octal,
    Backspace,
}

impl Button {
    fn apply(&self, x: i64) -> i64 {
        match self {
            Button::Append(n) => x * 10 + n,
            Button::Multiply(n) => x * n,
            Button::Divide(n) => x / n,
            Button::Replace { from, to } => {
                let rep_str = x.to_string().replace(&from.to_string(), &to.to_string());
                str::parse::<i64>(&rep_str).unwrap()
            }
            Button::Octal => {
                let oct_str = format!("{:o}", x);
                str::parse::<i64>(&oct_str).unwrap()
            }
            Button::Backspace => x / 10,
        }
    }
}

fn buttons(input: &str) -> IResult<&str, Vec<Button>> {
    let one_button = alt((
        map(
            separated_pair(parse_integer, tag("->"), parse_integer),
            |(a, b)| Button::Replace { from: a, to: b },
        ),
        map(parse_integer, |n| Button::Append(n)),
        preceded(tag("*"), map(parse_integer, |n| Button::Multiply(n))),
        preceded(tag("/"), map(parse_integer, |n| Button::Divide(n))),
        map(tag("oct"), |_| Button::Octal),
        map(tag("bksp"), |_| Button::Backspace),
    ));
    let one_button_bracketed = delimited(tag("["), one_button, tag("]"));
    let mut buttons = separated_list1(space1, one_button_bracketed);
    buttons.parse(input)
}

pub fn parse(input: &str) -> Vec<Button> {
    buttons(input.trim()).unwrap().1
}

fn solve(buttons: &[Button], cond: &dyn Fn(i64, i64) -> bool) -> Answer {
    let mut visited = FxHashSet::<i64>::new();
    let mut queue = VecDeque::<(i64, i64)>::new();

    queue.push_back((0, 0));

    while let Some((presses, n)) = queue.pop_front() {
        if visited.contains(&n) || !cond(presses, n) {
            continue;
        }
        visited.insert(n);

        for button in buttons.iter() {
            queue.push_back((presses + 1, button.apply(n)));
        }
    }

    Answer::Number(visited.iter().sum::<i64>())
}

pub fn part_a(input: &[Button]) -> Answer {
    let cond = |presses, _| -> bool { presses <= 3 };
    solve(input, &cond)
}

pub fn part_b(input: &[Button]) -> Answer {
    let cond = |_, num: i64| -> bool { num == 0 || num.ilog10() < 4 };
    solve(input, &cond)
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const TEST_INPUT: &str = indoc! {"
        [9] [*9] [/2] [1->9] [oct] [bksp]
    "};

    #[test]
    fn test_part_a() {
        let result = part_a(&parse(TEST_INPUT));
        assert_eq!(result, Answer::Number(4268));
    }

    #[test]
    fn test_part_b() {
        let result = part_b(&parse(TEST_INPUT));
        assert_eq!(result, Answer::Number(35332647));
    }

    #[test]
    #[ignore]
    fn test_real_input() {
        crate::check_real_input(2026, 5, Answer::Number(23672), Answer::Number(40676585));
    }
}
