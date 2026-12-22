use crate::Answer;
use crate::parsing::parse_integer;
use nom::character::complete::newline;
use nom::{
    IResult, Parser,
    bytes::complete::tag,
    character::complete::alpha1,
    sequence::{delimited, preceded},
};

fn parse(input: &str) -> IResult<&str, (&str, usize, usize)> {
    let seed = delimited(tag("Seed: "), alpha1, newline);
    let start = delimited(tag("Password start: "), parse_integer::<usize>, newline);
    let length = preceded(tag("Password length: "), parse_integer::<usize>);
    (seed, start, length).parse(input)
}

#[inline]
fn find_batch(a: usize, p: usize) -> usize {
    // iter   length L
    //   0      a
    //   1      a + 1
    //   2      a + 3
    //   k      L(k) = a + k * (k + 1) / 2
    //
    // given p, want to find first smallest k st. L(k) > p
    //
    //  a + k * (k + 1) / 2 > p
    //  k * (k + 1) / 2 > p - a
    //  4k2 + 4k + 1 > 8 (p - a) + 1
    //  (2k + 1)^2 > 8 (p - a) + 1
    //  k > (sqrt(8 (p - a) + 1) - 1) / 2
    //
    // Add 1 to get something strictly greater

    ((8 * (p - a) + 1).isqrt() + 1) / 2
}

#[inline]
fn find_char(seed: &str, mut p: usize) -> char {
    let a = seed.len();

    while p >= a {
        let k = find_batch(a, p);
        // where element 'p' is w.r.t. batch k
        let pos_in_batch = p - a - k * (k - 1) / 2;
        // reverse the position by indexing off of the end of the batch
        let pos_in_batch_rev = k - 1 - pos_in_batch;
        // position we copied from
        p = k - 1 + pos_in_batch_rev;
    }

    seed.chars().skip(p).next().unwrap()
}

pub fn part_a(input: &str) -> Answer {
    let (_, (seed, start, length)) = parse(input).unwrap();
    let password = (start - 1..start - 1 + length)
        .map(|p| find_char(seed, p))
        .collect::<String>();
    Answer::String(password.into())
}

pub fn part_b(input: &str) -> Answer {
    let (_, (seed, start, length)) = parse(input).unwrap();
    let start = start + 100000000000000;
    let password = (start - 1..start - 1 + length)
        .map(|p| find_char(seed, p))
        .collect::<String>();
    Answer::String(password.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    #[test]
    fn test_find_batch() {
        //  Example:
        //  abcde a cb edc caed ebcae cdebca accdebc
        //  00000 1 22 333 4444 55555 666666 7777777

        assert_eq!(find_batch(5, 5), 1);

        assert_eq!(find_batch(5, 6), 2);
        assert_eq!(find_batch(5, 7), 2);

        assert_eq!(find_batch(5, 8), 3);
        assert_eq!(find_batch(5, 9), 3);
        assert_eq!(find_batch(5, 10), 3);

        assert_eq!(find_batch(5, 11), 4);
        assert_eq!(find_batch(5, 12), 4);
        assert_eq!(find_batch(5, 13), 4);
        assert_eq!(find_batch(5, 14), 4);

        assert_eq!(find_batch(5, 15), 5);
        assert_eq!(find_batch(5, 16), 5);
        assert_eq!(find_batch(5, 17), 5);
        assert_eq!(find_batch(5, 18), 5);
        assert_eq!(find_batch(5, 19), 5);

        assert_eq!(find_batch(5, 20), 6);
        assert_eq!(find_batch(5, 21), 6);
        assert_eq!(find_batch(5, 22), 6);
        assert_eq!(find_batch(5, 23), 6);
        assert_eq!(find_batch(5, 24), 6);
    }

    #[test]
    fn test_find_char() {
        let seed = "abcde";
        let expected = "abcdeacbedccaedebcaecdebcaaccdebc";

        for (i, c) in expected.chars().enumerate() {
            assert_eq!(find_char(seed, i), c);
        }
    }

    const TEST_INPUT: &str = indoc! {"
        Seed: abcde
        Password start: 60
        Password length: 8
    "};

    #[test]
    fn test_part_a() {
        let result = part_a(TEST_INPUT);
        assert_eq!(result, Answer::String("dceacbed".into()));
    }

    #[test]
    fn test_part_b() {
        let result = part_b(TEST_INPUT);
        assert_eq!(result, Answer::String("edebcaac".into()));
    }

    #[test]
    #[ignore]
    fn test_real_input() {
        crate::check_real_input(
            2026,
            8,
            Answer::String("sjgdckfjgdpsdcsj".into()),
            Answer::String("psgcdpskfjjscdps".into()),
        );
    }
}
