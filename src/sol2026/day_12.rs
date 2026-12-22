use crate::{
    dir::Dir,
    hash::{FxHashMap, FxHashMapBuilder, FxHashSet, FxHashSetBuilder},
    heap::MinHeap,
};
use std::collections::VecDeque;

use crate::{Answer, dir::DIRECTIONS, map2d::Map, parsing::parse_matrix, vector::Vec2i};

use nom::{
    IResult, Parser,
    bytes::complete::tag,
    character::{
        anychar,
        complete::{line_ending, space1},
    },
    combinator::all_consuming,
    multi::{many1, separated_list1},
    sequence::{delimited, preceded},
};

#[derive(Debug)]
pub struct Room {
    id: char,
    recursive: Map<char>,
    mundane: Map<char>,
}

fn map(input: &str) -> IResult<&str, Map<char>> {
    (|x| parse_matrix(x, &|y| Ok(y)))
        .map(|x| Map::from_vecs(x))
        .parse(input)
}

fn rooms(input: &str) -> IResult<&str, Vec<Room>> {
    let room = (
        delimited(
            (tag("Room"), space1),
            delimited(tag("\""), anychar, tag("\"")),
            tag(":"),
        ),
        preceded(many1(line_ending), map),
        preceded(many1(line_ending), map),
    )
        .map(|(id, recursive, mundane)| Room {
            id,
            recursive,
            mundane,
        });

    all_consuming(separated_list1(many1(line_ending), room)).parse(input)
}

// Graph represented as adjacency list
struct Graph {
    side: usize,
    edges: FxHashMap<Vec2i, Vec<(Vec2i, usize)>>,
}

// Find all edges in mundane graph with BFS
fn solve_mundane(map: &Map<char>) -> Graph {
    assert_eq!(map.h, map.w, "Expected square map");

    let mut ret = Graph {
        side: map.h,
        edges: FxHashMap::new(),
    };

    let mut visited = map.same_size_with(false);
    let mut q: VecDeque<(Vec2i, usize)> = VecDeque::new();

    for idx1 in 0..map.h as i64 {
        for idx2 in [0, map.w as i64 - 1] {
            for p0 in [Vec2i::new(idx1, idx2), Vec2i::new(idx2, idx1)] {
                if map[&p0] != '.' {
                    continue;
                }

                q.clear();
                visited.set_constant(&false);
                q.push_back((p0, 0));

                // bfs from p0 to find connecting edges
                while let Some((p, dist)) = q.pop_front() {
                    if map.get(&p).map(|x| *x == '#').unwrap_or(true) {
                        continue;
                    }
                    if visited[&p] {
                        continue;
                    }
                    visited[&p] = true;

                    // if we got to an edge
                    if p != p0 && map.on_any_edge(&p) {
                        ret.edges.entry(p0).or_default().push((p, dist));
                    } else {
                        for dir in DIRECTIONS {
                            q.push_back((p.step(dir, 1), dist + 1));
                        }
                    }
                }
            }
        }
    }

    ret
}

fn on_inner_edge(p: &Vec2i, side: i64, dir: Dir) -> bool {
    match dir {
        Dir::N => p.y() == 0,
        Dir::S => p.y() == side - 1,
        Dir::W => p.x() == 0,
        Dir::E => p.x() == side - 1,
        _ => unreachable!(),
    }
}

// Find all edges in recursive graph given depth-1 solutions 'previous'
fn solve_recursive(map: &Map<char>, previous: &FxHashMap<char, Graph>) -> Graph {
    assert_eq!(map.h, map.w, "Expected square map");

    let side_out = map.h as i64;
    let side_in = previous.iter().next().unwrap().1.side as i64;

    let mut ret = Graph {
        side: (side_out * side_in) as usize,
        edges: FxHashMap::new(),
    };

    // collect edge points as starting points for Djikstra
    let mut edge_points: Vec<(Vec2i, Vec2i)> = Vec::new();
    for step in 0..side_out {
        for (x_out, y_out, in_ax, in_val) in [
            (0, step, 0, 0),                      // left
            (side_out - 1, step, 0, side_in - 1), // right
            (step, 0, 1, 0),                      // top
            (step, side_out - 1, 1, side_in - 1), // bot
        ] {
            let p_out = Vec2i::new(x_out, y_out);
            for p_in in previous[&map[&p_out]]
                .edges
                .keys()
                .filter(|ij| ij[in_ax] == in_val)
            {
                edge_points.push((p_out, *p_in));
            }
        }
    }

    // state (p_out, p_in, dist)
    let pq_cmp = |i1: &(Vec2i, Vec2i, usize), i2: &(Vec2i, Vec2i, usize)| i1.2.cmp(&i2.2);
    let mut pq = MinHeap::new(pq_cmp);
    let mut visited: FxHashSet<(Vec2i, Vec2i)> = FxHashSet::new();

    // run Djikstra to get an edge-to-edge distance graph
    for (p0_out, p0_in) in edge_points {
        pq.clear();
        visited.clear();

        pq.push((p0_out, p0_in, 0));

        while let Some((p_out, p_in, dist)) = pq.pop() {
            if !visited.insert((p_out, p_in)) {
                continue;
            }

            // stop update output graph if we reached an edge
            let is_on_any_edge = DIRECTIONS
                .iter()
                .any(|d| map.on_edge(&p_out, *d) && on_inner_edge(&p_in, side_in, *d));
            if (p_out, p_in) != (p0_out, p0_in) && is_on_any_edge {
                ret.edges
                    .entry(p0_out * side_in as i64 + p0_in)
                    .or_default()
                    .push((p_out * side_in as i64 + p_in, dist));
            } else {
                // traverse in-block edges
                for (q_in, edge_dist) in previous[&map[&p_out]]
                    .edges
                    .get(&p_in)
                    .into_iter()
                    .flatten()
                {
                    pq.push((p_out, *q_in, dist + edge_dist))
                }

                // traverse cross-block edges
                for dir in DIRECTIONS.iter() {
                    if let Some(q_out) = map.step_within(&p_out, *dir, 1) {
                        if on_inner_edge(&p_in, side_in, *dir) {
                            let q_in = match dir {
                                Dir::N => p_in.with_y(side_in - 1),
                                Dir::S => p_in.with_y(0),
                                Dir::W => p_in.with_x(side_in - 1),
                                Dir::E => p_in.with_x(0),
                                _ => unreachable!(),
                            };

                            pq.push((q_out, q_in, dist + 1))
                        }
                    }
                }
            }
        }
    }

    ret
}

pub fn parse(input: &str) -> Vec<Room> {
    rooms(input.trim()).unwrap().1
}

pub fn part_a(rooms: &[Room]) -> Answer {
    // mundane solution for each room
    let mut solutions = rooms
        .iter()
        .map(|r| {
            let g = solve_mundane(&r.mundane);
            (r.id, g)
        })
        .collect::<FxHashMap<char, Graph>>();

    // recusrsive solution for each room
    for _ in 0..9 {
        let new_solutions = rooms
            .iter()
            .map(|r| {
                let g = solve_recursive(&r.recursive, &solutions);
                (r.id, g)
            })
            .collect::<FxHashMap<char, Graph>>();

        solutions = new_solutions;
    }

    let final_map = &solutions[&'T'];

    let response = final_map
        .edges
        .iter()
        .filter(|(x, _)| x.x() == 0)
        .flat_map(|(_, edges)| edges)
        .filter_map(|(y, dist)| (y.x() as usize == final_map.side - 1).then_some(*dist))
        .min()
        .unwrap();

    Answer::Number(response as i64)
}

pub fn part_b(_: &[Room]) -> Answer {
    Answer::default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const TEST_INPUT: &str = indoc! {"
        Room \"T\":

        92tt9
        2929t
        TTt2T
        ttt29
        99t9t

        ##.##
        ##..#
        ..#..
        #...#
        ##.##


        Room \"t\":

        t9tt9
        9t2tt
        t9t9t
        tt22t
        9tt29

        ##.##
        ##..#
        ..#..
        #..##
        ##.##


        Room \"9\":

        92229
        ttt9t
        t2ttt
        t9t29
        9tt9t

        ##.##
        ###.#
        ..#..
        #.###
        ##.##


        Room \"2\":

        92299
        222t2
        222t2
        9t222
        29229

        ##.##
        #..##
        ..#..
        ##..#
        ##.##
    "};

    #[test]
    fn test_part_a() {
        let result = part_a(&parse(TEST_INPUT));
        assert_eq!(result, Answer::Number(19472200));
    }

    #[test]
    #[ignore]
    fn test_real_input() {
        crate::check_real_input(
            2026,
            12,
            Answer::Number(797942033276968),
            Answer::Unimplemented,
        );
    }
}
