use crate::{
    Answer,
    map2d::Map,
    parsing::{parse_integer, parse_matrix, parse_row_of_ints},
};

use nom::{
    IResult, Parser,
    bytes::complete::tag,
    character::complete::line_ending,
    combinator::all_consuming,
    multi::{many1, separated_list1},
    sequence::{preceded, separated_pair, terminated},
};

#[derive(Debug)]
pub struct Region {
    h: usize,
    w: usize,
    pieces: Vec<i64>,
}

fn parse_input(input: &str) -> IResult<&str, (Vec<Map<char>>, Vec<Region>)> {
    let piece = preceded((parse_integer::<usize>, tag(":"), line_ending), |x| {
        parse_matrix(x, &|y| Ok(y))
    })
    .map(|l| Map::from_vecs(l));

    let region = (
        terminated(
            separated_pair(parse_integer, tag("x"), parse_integer),
            tag(": "),
        ),
        parse_row_of_ints,
    )
        .map(|((w, h), pieces)| Region { h, w, pieces });

    all_consuming(separated_pair(
        separated_list1(many1(line_ending), piece),
        many1(line_ending),
        separated_list1(line_ending, region),
    ))
    .parse(input)
}

pub fn parse(input: &str) -> (Vec<Map<char>>, Vec<Region>) {
    parse_input(input.trim()).unwrap().1
}

pub fn part_a((pieces, regions): &(Vec<Map<char>>, Vec<Region>)) -> Answer {
    let piece_sizes = pieces
        .iter()
        .map(|p| p.iter_values().filter(|x| **x == '#').count())
        .collect::<Vec<_>>();

    let mut ret = 0;
    for region in regions.iter() {
        let required_pieces = region
            .pieces
            .iter()
            .zip(piece_sizes.iter())
            .map(|(p_count, p_size)| *p_count * *p_size as i64)
            .sum::<i64>();
        if required_pieces <= region.h as i64 * region.w as i64 {
            ret += 1;
        }
    }

    Answer::Number(ret)
}

pub fn part_b(_: &(Vec<Map<char>>, Vec<Region>)) -> Answer {
    Answer::default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const TEST_INPUT: &str = indoc! {"
        0:
        ###
        ##.
        ##.

        1:
        ###
        ##.
        .##

        2:
        .##
        ###
        ##.

        3:
        ##.
        ###
        ##.

        4:
        ###
        #..
        ###

        5:
        ###
        .#.
        ###

        4x4: 0 0 0 0 2 0
        12x5: 1 0 1 0 2 2
        12x5: 4 0 1 0 3 2
    "};

    #[test]
    fn test_part_a() {
        let result = part_a(&parse(TEST_INPUT));
        assert_eq!(result, Answer::Number(2));
    }

    #[test]
    fn test_part_b() {
        let result = part_b(&parse(TEST_INPUT));
        assert_eq!(result, Answer::Unimplemented);
    }

    #[test]
    #[ignore]
    fn test_real_input() {
        crate::check_real_input(2025, 12, Answer::Number(531), Answer::Unimplemented);
    }
}
