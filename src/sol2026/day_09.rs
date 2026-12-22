use crate::Answer;
use crate::container::StaticVec;
use crate::dir::{DIRECTIONS, Dir};
use crate::map2d::Map;
use crate::vector::Vec2i;
use itertools::Itertools;

#[inline]
fn dirs(c: char) -> &'static [Dir; 2] {
    match c {
        '-' => &[Dir::W, Dir::E],
        '|' => &[Dir::N, Dir::S],
        'L' => &[Dir::N, Dir::E],
        'J' => &[Dir::N, Dir::W],
        '7' => &[Dir::S, Dir::W],
        'F' => &[Dir::S, Dir::E],
        _ => unreachable!(),
    }
}

#[inline]
fn connectivity(dir: Dir) -> [char; 3] {
    match dir {
        Dir::E => ['-', 'F', 'L'],
        Dir::N => ['|', 'J', 'L'],
        Dir::S => ['|', 'F', '7'],
        Dir::W => ['-', 'J', '7'],
        _ => unreachable!(),
    }
}

// Check if 'test' is valid at 'ij'
fn is_valid(map: &Map<char>, ij: &Vec2i, test: char) -> bool {
    for dir in DIRECTIONS {
        if connectivity(dir).contains(&test) {
            // can go there, must be connected
            match map.get(&ij.step(dir, 1)) {
                None | Some('#') => {
                    return false;
                }
                Some(c) if *c != '.' => {
                    if !connectivity(dir.turn_around()).contains(c) {
                        return false;
                    }
                }
                _ => {}
            }
        } else {
            // cannot go there, must not be connected
            if let Some(c) = map.get(&ij.step(dir, 1)) {
                if connectivity(dir.turn_around()).contains(c) {
                    return false;
                }
            }
        }
    }

    true
}

fn fill_map(map: &mut Map<char>) -> bool {
    let mut changed = false;

    for ij in map.iter_coords() {
        if map[&ij] != '.' {
            continue;
        }

        match "|-FJ7L"
            .chars()
            .filter(|c| is_valid(&map, &ij, *c))
            .exactly_one()
        {
            Ok(c) => {
                map[&ij] = c;
                changed = true;
            }
            Err(_) => {}
        }
    }
    changed
}

fn cost(map: &Map<char>) -> i64 {
    map.iter()
        .map(|(ij, v)| {
            let cost = match v {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            };

            let multiplier = 1 + ij.y() + 1000 * ij.x();
            cost * multiplier
        })
        .sum()
}

pub fn parse(input: &str) -> Map<char> {
    Map::from_lines(input.trim().lines(), &|x| x)
}

pub fn part_a(input: &Map<char>) -> Answer {
    let mut map = input.clone();
    loop {
        if !fill_map(&mut map) {
            break;
        }
    }
    Answer::Number(cost(&map))
}

fn creates_loop(map: &Map<char>, ij: &Vec2i, test: char, num_blocked: usize) -> bool {
    let mut visited = 0;

    let mut state = ij.clone();
    let mut dir = dirs(test)[0];

    loop {
        state = state.step(dir, 1);
        visited += 1;

        if state == *ij {
            return visited + num_blocked != map.size();
        }

        match map[&state] {
            '.' => return false,
            c if c != '#' => {
                let incoming_dir = dir.turn_around();
                let outgoing_dir = dirs(c)
                    .iter()
                    .filter(|x| **x != incoming_dir)
                    .next()
                    .unwrap();
                dir = *outgoing_dir;
            }
            _ => unreachable!(),
        }
    }
}

pub fn part_b(input: &Map<char>) -> Answer {
    let mut map = input.clone();
    let num_blocked = map.iter_values().filter(|x| **x == '#').count();

    loop {
        if !fill_map(&mut map) {
            break;
        }
    }

    let mut unassigned = map
        .iter()
        .filter(|(_, v)| **v == '.')
        .map(|(ij, _)| ij)
        .collect::<Vec<_>>();
    let mut assigned: Vec<(Vec2i, StaticVec<char, 6>)> = Vec::with_capacity(map.h * map.w);

    while let Some(test_ij) = unassigned.last().cloned() {
        let mut candidates = "|-FJ7L"
            .chars()
            .filter(|c| {
                is_valid(&map, &test_ij, *c) && !creates_loop(&map, &test_ij, *c, num_blocked)
            })
            .collect::<StaticVec<char, 6>>();

        if let Some(c) = candidates.pop_back() {
            // new assignment
            map[&test_ij] = c;
            assigned.push((test_ij, candidates));
            unassigned.pop();
        } else {
            // contradiction, backtrack

            // pop assigned with no addiitonal candidates
            while assigned.last().unwrap().1.is_empty() {
                let (last_ij, _) = assigned.pop().unwrap();
                map[&last_ij] = '.';
                unassigned.push(last_ij);
            }

            // advance to next candidate
            let last_ij = assigned.last().unwrap().0;
            if let Some(next_opt) = assigned.last_mut().unwrap().1.pop_back() {
                map[&last_ij] = next_opt;
            }
        }

        // focus on neighborhood of most recent point for better branching
        unassigned.sort_by_key(|ij| -(*ij - test_ij).norm_sq());
    }

    Answer::Number(cost(&map))
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const TEST_INPUT1: &str = indoc! {"
        ...#..
        ......
        F...F.
        L..7..
        ......
        ...#..
    "};

    const TEST_INPUT2: &str = indoc! {"
        ..........
        .|.F..|...
        ..|....-..
        ...L.F-..J
        L...#...-.
        .....-...|
        ..7#L..|..
        |.........
        ..||..-.-.
        ..........
    "};

    #[test]
    fn test_part_a_1() {
        let result = part_a(&parse(TEST_INPUT1));
        assert_eq!(result, Answer::Number(290521));
    }

    #[test]
    fn test_part_a_2() {
        let result = part_a(&parse(TEST_INPUT2));
        assert_eq!(result, Answer::Number(1853455));
    }

    #[test]
    fn test_part_b_1() {
        let result = part_b(&parse(TEST_INPUT1));
        assert_eq!(result, Answer::Number(662985));
    }

    #[test]
    fn test_part_b_2() {
        let result = part_b(&parse(TEST_INPUT2));
        assert_eq!(result, Answer::Number(2663193));
    }

    #[test]
    #[ignore]
    fn test_real_input() {
        crate::check_real_input(
            2026,
            9,
            Answer::Number(8023509727),
            Answer::Number(8776825166),
        );
    }
}
