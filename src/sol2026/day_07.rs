use crate::hash::{FxHashMap, FxHashMapBuilder};
use crate::lineq::{Equation, LinearSystem, solve_linear_system};
use crate::parsing::parse_integer;
use crate::{Answer, vector::Vec2i};
use nom::character::complete::newline;
use nom::character::one_of;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{alpha1, space0, space1},
    multi::separated_list1,
    sequence::{pair, preceded, separated_pair},
};

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub enum Location {
    // p = d
    At(Vec2i),
    // p = q + d
    RelativeTo(String, Vec2i),
    // 2 * p = q1 + q2
    Between(String, String),
}

fn locations(input: &str) -> IResult<&str, Vec<(&str, Location)>> {
    let signed = |input| {
        pair(one_of("+-"), parse_integer::<i64>)
            .map(|(sign, n)| if sign == '-' { -n } else { n })
            .parse(input)
    };

    let at = preceded(
        (tag("at"), space1),
        separated_pair(parse_integer, tag(","), parse_integer),
    )
    .map(|(c1, c2)| Location::At(Vec2i::new(c1, c2)));

    let relative = separated_pair(
        separated_pair(signed, tag(","), signed),
        (space1, tag("from"), space1),
        alpha1,
    )
    .map(|((c1, c2), id)| Location::RelativeTo(id.to_string(), Vec2i::new(c1, c2)));

    let between = preceded(
        (tag("between"), space1),
        separated_pair(alpha1, (space1, tag("and"), space1), alpha1),
    )
    .map(|(a, b): (&str, &str)| Location::Between(a.to_owned(), b.to_owned()));

    let line = separated_pair(
        alpha1,
        (space1, tag("is"), space1),
        alt((at, relative, between)),
    );
    separated_list1(newline, preceded(space0, line)).parse(input)
}

pub fn parse(input: &str) -> Vec<(&str, Location)> {
    locations(input.trim()).unwrap().1
}

fn solve(target: &str, locations: &[(&str, Location)]) -> Answer {
    let mut n_to_idx = FxHashMap::<&str, usize>::new();
    let mut index = |n| -> usize {
        let size = n_to_idx.len();
        *n_to_idx.entry(n).or_insert(size)
    };

    // parse into equations

    let mut system = locations
        .iter()
        .map(|(s, loc)| {
            let s_idx = index(s);
            match loc {
                Location::At(p) => Equation::new(&[(s_idx, 1)], *p),
                // p = q + d
                Location::RelativeTo(q, d) => Equation::new(&[(s_idx, 1), (index(q), -1)], *d),
                // 2 * p = q1 + q2
                Location::Between(q1, q2) => Equation::new(
                    &[(s_idx, 2), (index(q1), -1), (index(q2), -1)],
                    Vec2i::zero(),
                ),
            }
        })
        .collect::<LinearSystem<i64, Vec2i>>();

    // solve linear system

    let sol = solve_linear_system(&mut system);

    if let Some(x_val) = sol[index(target)] {
        Answer::NumberPair(x_val.x(), x_val.y())
    } else {
        unreachable!("Variable '{}' is free in solution", target);
    }
}

pub fn part_a(input: &[(&str, Location)]) -> Answer {
    solve("SHOVEL", input)
}

pub fn part_b(input: &[(&str, Location)]) -> Answer {
    solve("X", input)
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const TEST_INPUT: &str = indoc! {"
        A is at 10606,13707
        B is +17,-161 from A
        C is -91,+60 from D
        E is at 10379,13888
        G is +0,-0 from H
        SHOVEL is between F and C
        F is at 9960,13817
        D is between E and B
        H is between X and I
        I is between F and C
        H is +2,+1 from A
    "};

    #[test]
    fn test_part_a() {
        let result = part_a(&parse(TEST_INPUT));
        assert_eq!(result, Answer::NumberPair(10185, 13797));
    }

    #[test]
    fn test_part_b() {
        let result = part_b(&parse(TEST_INPUT));
        assert_eq!(result, Answer::NumberPair(11031, 13619));
    }

    #[test]
    #[ignore]
    fn test_real_input() {
        crate::check_real_input(
            2026,
            7,
            Answer::NumberPair(11331, 11094),
            Answer::NumberPair(19932, 13975),
        );
    }
}
