use std::ops::Neg;

use crate::Answer;

fn index(c: char) -> i64 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!("Invalid program"),
    }
}

fn solve<T>(chars: T) -> i64
where
    T: Iterator<Item = char>,
{
    let mut step: i64 = 0;
    for x in chars {
        step += 1 + (index(x) - step - 1).rem_euclid(6);
    }
    step
}

pub fn parse(input: &str) -> &str {
    input.trim()
}

pub fn part_a(input: &str) -> Answer {
    let result = solve(input.chars());
    Answer::Number(result)
}

pub fn part_b(input: &str) -> Answer {
    let mut program = input.chars().collect::<Vec<_>>();
    program.sort_by_key(|c| index(*c).neg().rem_euclid(6));
    let result = solve(program.into_iter());
    Answer::Number(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_a() {
        assert_eq!(part_a(parse("roygbv")), Answer::Number(11));
        assert_eq!(part_a(parse("vbgyor")), Answer::Number(30));
        assert_eq!(part_a(parse("vvvvvv")), Answer::Number(35));
    }

    #[test]
    fn test_part_b() {
        assert_eq!(part_b(parse("rybryb")), Answer::Number(32));
        assert_eq!(part_b(parse("vrvbvg")), Answer::Number(33));
        assert_eq!(part_b(parse("groovyyoyo")), Answer::Number(55));
        assert_eq!(part_b(parse("roygbvroygbvroygbv")), Answer::Number(103));
    }

    #[test]
    #[ignore]
    fn test_real_input() {
        crate::check_real_input(2026, 2, Answer::Number(3625), Answer::Number(6007));
    }
}
