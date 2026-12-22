use crate::{
    container::StaticVec,
    ival::{Ival, merge_ivals},
};
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::{
        complete::{newline, space0, space1},
        one_of,
    },
    combinator::opt,
    multi::separated_list1,
    sequence::{delimited, preceded},
};

use crate::{Answer, parsing::parse_signed_integer};

#[derive(Debug, Clone, Copy)]
enum Value {
    Variable,
    Scalar(i64),
}

#[derive(Debug, Clone, Copy)]
struct Guard {
    sat: Ival,
    unsat: Ival,
}

impl Guard {
    fn from_data(lhs: Value, rel: char, rhs: Value) -> Self {
        match (lhs, rel, rhs) {
            (Value::Variable, '>', Value::Scalar(x)) => Self {
                sat: Ival::new(x + 1, i64::MAX),
                unsat: Ival::new(i64::MIN, x),
            },
            (Value::Variable, '<', Value::Scalar(x)) => Self {
                sat: Ival::new(i64::MIN, x - 1),
                unsat: Ival::new(x, i64::MAX),
            },
            _ => unreachable!(),
        }
    }
}

#[derive(Debug)]
pub struct Instruction {
    sign: i64,
    b: i64,
    g: Option<Guard>,
}

impl Instruction {
    fn from_data(lhs: Value, op: char, rhs: Value, g: Option<Guard>) -> Self {
        match (lhs, op, rhs) {
            (Value::Variable, '+', Value::Scalar(b)) | (Value::Scalar(b), '+', Value::Variable) => {
                Self { sign: 1, b, g }
            }
            (Value::Variable, '-', Value::Scalar(b)) => Self { sign: 1, b: -b, g },
            (Value::Scalar(b), '-', Value::Variable) => Self { sign: -1, b, g },
            _ => unreachable!(),
        }
    }

    fn apply(&self, x: i64) -> i64 {
        if self.g.map(|g| g.sat.contains(x)).unwrap_or(true) {
            self.sign * x + self.b
        } else {
            x
        }
    }

    fn inverse(&self, y: Ival) -> StaticVec<Ival, 2> {
        // y = sx + b   if g(x)
        //      x       otherwise
        //
        // y = sx + b  ->  x = s (y - b)

        let xa = self.sign * (y.lo - self.b);
        let xb = self.sign * (y.hi - self.b);
        let x_ival = Ival::new(xa.min(xb), xa.max(xb));

        let mut ret = StaticVec::new();
        if let Some(guard) = &self.g {
            ret.push(y.intersect(&guard.unsat));
            ret.push(x_ival.intersect(&guard.sat));
        } else {
            ret.push(x_ival);
        }
        ret
    }
}

fn value(input: &str) -> IResult<&str, Value> {
    let mut parser = alt((
        tag("acc").map(|_| -> Value { Value::Variable }),
        parse_signed_integer.map(|x| -> Value { Value::Scalar(x) }),
    ));
    parser.parse(input)
}

fn instructions(input: &str) -> IResult<&str, Vec<Instruction>> {
    let guard = (
        delimited((space0, tag("if"), space1), value, space1),
        one_of("><"),
        delimited(space1, value, space0),
    )
        .map(|(lhs, rel, rhs)| Guard::from_data(lhs, rel, rhs));

    let instruction = preceded(
        tag("acc = "),
        (
            value,
            delimited(space1, one_of("+-"), space1),
            value,
            opt(guard),
        ),
    )
    .map(|(lhs, op, rhs, guard)| Instruction::from_data(lhs, op, rhs, guard));

    separated_list1(newline, instruction).parse(input)
}

const TARGET: i64 = 2026;

pub fn parse(input: &str) -> Vec<Instruction> {
    instructions(input).unwrap().1
}

pub fn part_a(instructions: &[Instruction]) -> Answer {
    let result = instructions.iter().fold(TARGET, |cur, is| is.apply(cur));
    Answer::Number(result)
}

pub fn part_b(instructions: &[Instruction]) -> Answer {
    let result = instructions
        .iter()
        .rev()
        .fold(vec![Ival::singleton(TARGET)], |ivals, is| {
            let mut is_new = ivals.iter().flat_map(|ival| is.inverse(*ival)).collect();
            merge_ivals(&mut is_new);
            is_new
        });
    let response = result.iter().map(|x| x.len()).sum();

    Answer::Number(response)
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const TEST_INPUT: &str = indoc! {"
        acc = acc + 48 if acc < 460
        acc = 1538 - acc
        acc = 2109 - acc if acc > 1055
        acc = acc + 513
        acc = acc + -8 if acc > 1554
        acc = 3937 - acc
        acc = 4773 - acc if acc > 2385
        acc = acc + 1 if acc > 2380
        acc = 4765 - acc if acc < 2382
        acc = acc + -1 if acc < 2384
        acc = 4769 - acc if acc < 2385
        acc = acc + -359
    "};

    #[test]
    fn test_part_a() {
        let result = part_a(&parse(TEST_INPUT));
        assert_eq!(result, Answer::Number(3545));
    }

    #[test]
    fn test_part_b() {
        let result = part_b(&parse(TEST_INPUT));
        assert_eq!(result, Answer::Number(40));
    }

    #[test]
    #[ignore]
    fn test_real_input() {
        crate::check_real_input(
            2026,
            11,
            Answer::Number(314247458),
            Answer::Number(163293104111616),
        );
    }
}
