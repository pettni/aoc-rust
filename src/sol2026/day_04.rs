use crate::Answer;

fn solve(problem: &str) -> Option<String> {
    // j:th character for an i-length pattern, if one exists
    let determine_jth_char = |i, j| -> Option<char> {
        problem
            .chars()
            .skip(j)
            .step_by(i)
            .try_fold('?', |acc, c| match (acc, c) {
                (a, '?') | ('?', a) => Some(a),
                (a, b) if a == b => Some(a),
                _ => None,
            })
    };

    // solve length i pattern
    let solve_i = |i| -> Option<String> { (0..i).map(|j| determine_jth_char(i, j)).collect() };

    // find shortest by iterating from 1
    (1..problem.len() + 1).map(|i| solve_i(i)).flatten().next()
}

pub fn parse(input: &str) -> Vec<&str> {
    input.trim().lines().collect()
}

pub fn part_a(input: &[&str]) -> Answer {
    let answer: usize = input
        .iter()
        .copied()
        .map(&solve)
        .flatten()
        .map(|x| x.len())
        .sum();
    Answer::Number(answer as i64)
}

pub fn part_b(input: &[&str]) -> Answer {
    let long_input = input.join("");
    let answer = solve(&long_input);
    Answer::Number(answer.unwrap().len() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const TEST_INPUT1: &str = indoc! {"
        rgbrgbrgbr
        ?rv
        o??v???y
        ??bg?v??
        ??b?????
        ???
    "};

    const TEST_INPUT2: &str = indoc! {"
        rro??
        ?g
        ?g???
        ??r?????
        ??g?
        ??
        yy?v?o
        ???v
        b?g??
        ?y??v?or
        ????r?o
        ??
        ?????
        ?r??v?r
    "};

    #[test]
    fn test_part_a() {
        let result = part_a(&parse(TEST_INPUT1));
        assert_eq!(result, Answer::Number(16));
    }

    #[test]
    fn test_part_b() {
        let result = part_b(&parse(TEST_INPUT2));
        assert_eq!(result, Answer::Number(16));
    }

    #[test]
    #[ignore]
    fn test_real_input() {
        crate::check_real_input(2026, 4, Answer::Number(8101), Answer::Number(1628));
    }
}
