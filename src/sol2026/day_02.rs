use crate::{Answer, hash::FxCounter};

fn solve(chars: &Vec<char>) -> i64 {
    let mut step: i64 = 0;
    for x in chars.iter() {
        let char_idx: i64 = match *x {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!("Invalid program"),
        };
        step += 1 + (char_idx - step - 1).rem_euclid(6);
    }
    step
}

pub fn part_a(input: &str) -> Answer {
    let program = input.trim().chars().collect::<Vec<_>>();
    let result = solve(&program);
    Answer::Number(result)
}

pub fn part_b(input: &str) -> Answer {
    let mut program = input.trim().chars().collect::<Vec<_>>();
    program.sort_by_key(|c| match c {
        'r' => 0,
        'o' => 5,
        'y' => 4,
        'g' => 3,
        'b' => 2,
        'v' => 1,
        _ => unreachable!("Invalid program"),
    });
    let result = solve(&program);
    Answer::Number(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_a() {
        assert_eq!(part_a("roygbv"), Answer::Number(11));
        assert_eq!(part_a("vbgyor"), Answer::Number(30));
        assert_eq!(part_a("vvvvvv"), Answer::Number(35));
    }

    #[test]
    fn test_part_b() {
        assert_eq!(part_b("rybryb"), Answer::Number(32));
        assert_eq!(part_b("vrvbvg"), Answer::Number(33));
        assert_eq!(part_b("groovyyoyo"), Answer::Number(55));
        assert_eq!(part_b("roygbvroygbvroygbv"), Answer::Number(103));
    }
}
