use crate::hash::{FxHashSet, FxHashSetBuilder};
use std::cmp::Ordering;
use std::collections::VecDeque;

use crate::Answer;
use crate::container::StaticVec;
use crate::dir::DIRECTIONS;
use crate::heap::MinHeap;
use crate::map2d::Map;
use crate::vector::Vec2i;

#[derive(Debug, Clone, PartialEq)]
enum Tile {
    Blocked,
    Free,
}

#[derive(Debug, Clone)]
struct Problem {
    map: Map<Tile>,
    robots: Vec<Vec2i>,
    goals: Vec<Vec2i>,
}

fn parse_problem(data: &str) -> Problem {
    let map_char = Map::<char>::from_lines(data.lines(), &|x| x);
    let robots = map_char
        .iter()
        .filter(|(_, v)| **v == '@')
        .map(|(ij, _)| ij)
        .collect();

    let goals = map_char
        .iter()
        .filter(|(_, v)| **v == 'S')
        .map(|(ij, _)| ij)
        .collect();

    Problem {
        map: map_char.map(|x| match x {
            '#' => Tile::Blocked,
            '.' | '@' | 'S' => Tile::Free,
            _ => unreachable!(),
        }),
        robots,
        goals,
    }
}

fn solve_bfs(map: &Map<Tile>, starts: &[Vec2i]) -> Map<i64> {
    let mut pq: VecDeque<(Vec2i, i64)> = VecDeque::new();
    for start in starts.iter() {
        pq.push_back((*start, 0));
    }
    let mut ret: Map<i64> = map.same_size_with(-1);
    while let Some((cur, cnt)) = pq.pop_front() {
        if map[&cur] == Tile::Blocked || ret[&cur] >= 0 {
            continue;
        }
        ret[&cur] = cnt;
        for dir in DIRECTIONS {
            pq.push_back((cur.step(dir, 1), cnt + 1));
        }
    }
    ret
}

pub fn part_a(input: &str) -> Answer {
    let sol = input
        .trim()
        .split("\n\n")
        .map(|x| parse_problem(x))
        .map(|problem| {
            let costmap = solve_bfs(&problem.map, &problem.goals);
            (0..problem.robots.len())
                .map(|i| costmap[&problem.robots[i]])
                .sum::<i64>()
        })
        .product::<i64>();

    Answer::Number(sol)
}

const SIZE: usize = 12;
type SVec = StaticVec<Vec2i, SIZE>;

fn solve_robots(problem: &Problem) -> i64 {
    // solve reverse bfs from goal to get costmap per-robot
    let costmap = solve_bfs(&problem.map, &problem.goals);

    let ps: SVec = problem.robots.iter().cloned().collect::<SVec>();

    // a-star objective f(x) = g(x) + h(x)
    let cmp = |(p1, cnt1): &(SVec, i64), (p2, cnt2): &(SVec, i64)| -> Ordering {
        let dist = |ps: &SVec| -> i64 { ps.iter().map(|p| costmap[p]).max().unwrap() };
        (dist(p1) + cnt1).cmp(&(dist(p2) + cnt2))
    };

    let mut pq = MinHeap::new(cmp);
    pq.push((ps, 0));

    let mut visited: FxHashSet<SVec> = FxHashSet::new();

    while let Some((cur, cnt)) = pq.pop() {
        if !visited.insert(cur.clone()) {
            continue;
        }

        if cur.iter().all(|p| costmap[p] == 0) {
            return cnt;
        }

        for dir in DIRECTIONS {
            let moved = cur
                .iter()
                .map(|p| {
                    let new_p = p.step(dir, 1);
                    match problem.map[&new_p] {
                        Tile::Blocked => *p,
                        Tile::Free => new_p,
                    }
                })
                .collect::<SVec>();
            pq.push((moved, cnt + 1));
        }
    }

    unreachable!();
}

pub fn part_b(input: &str) -> Answer {
    let sol = input
        .trim()
        .split("\n\n")
        .map(|x| {
            let problem = parse_problem(x);
            solve_robots(&problem)
        })
        .product::<i64>();

    Answer::Number(sol)
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const TEST_INPUT: &str = indoc! {"
        ###################
        #@#...#@....#@....#
        #.#.#.#.###.#.#####
        #...#.#.#.#.#.#...#
        #.#####.#.#.#.#.#.#
        #....S#...#S#...#S#
        ###################

        #########################
        #@..#.#@....#@..#.#@....#
        #.###.#.#####.#.#.#####.#
        #.....#.#...#.#.#.#.#...#
        #####.#.#.###.###.#.#.###
        #....S#....S#....S#....S#
        #########################

        #########################
        #@..#...#@....#.#@......#
        #.#.#.#.#.#####.#.#.#####
        #.#...#.#.#.....#.#.....#
        #.#######.#.###.#.#####.#
        #...#...#.#...#.#.#...#.#
        #.#.#.###.###.#.#.###.#.#
        #.#....S#.....#S#...#..S#
        #########################
    "};

    #[test]
    fn test_part_a() {
        let result = part_a(TEST_INPUT);
        assert_eq!(result, Answer::Number(48384));
    }

    #[test]
    fn test_part_b() {
        let result = part_b(TEST_INPUT);
        assert_eq!(result, Answer::Number(21 * 16 * 34));
    }

    #[test]
    #[ignore]
    fn test_real_input() {
        crate::check_real_input(
            2026,
            10,
            Answer::Number(69670379520),
            Answer::Number(1369728000),
        );
    }
}
