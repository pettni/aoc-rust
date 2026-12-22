use std::collections::VecDeque;

use crate::Answer;
use crate::hash::{FxHashMap, FxHashMapBuilder, FxHashSet, FxHashSetBuilder};
use crate::vector::Vec2i;

fn parse_neighbors(input: &str) -> FxHashMap<usize, FxHashSet<usize>> {
    let mut neighbors = FxHashMap::<usize, FxHashSet<usize>>::new();

    for row in input.trim().lines() {
        let mut split = row.split("-");
        let lhs = split.next().map(str::parse::<usize>).unwrap().unwrap();

        for rhs in split
            .next()
            .unwrap()
            .split(",")
            .map(|x| str::parse::<usize>(x).unwrap())
        {
            neighbors.entry(lhs).or_default().insert(rhs);
            neighbors.entry(rhs).or_default().insert(lhs);
        }
    }

    neighbors
}

pub fn part_a(input: &str) -> Answer {
    let neighbors = parse_neighbors(input);
    let mut candidates = neighbors.keys().copied().collect::<FxHashSet<usize>>();

    while candidates.len() > 1 {
        let kill_list = candidates
            .iter()
            .filter(|c| {
                let num_neighbors = neighbors[c]
                    .iter()
                    .filter(|n| candidates.contains(n))
                    .count();
                num_neighbors < 4
            })
            .copied()
            .collect::<FxHashSet<usize>>();
        candidates.retain(|x| !kill_list.contains(x));
    }

    Answer::Number(*candidates.iter().next().unwrap() as i64)
}

fn solve_b(input: &str, target: usize, p1: Vec2i, p2: Vec2i, p3: Vec2i) -> Answer {
    // establish local (i, j) coordinates
    let neighbors = parse_neighbors(input);

    let init = neighbors
        .iter()
        .filter(|(_, es)| es.len() == 2)
        .map(|(n, _)| n)
        .next()
        .unwrap();
    let mut init_iter = neighbors[init].iter();
    let n1 = init_iter.next().unwrap();
    let n2 = init_iter.next().unwrap();

    // anchor first three coordinates
    let mut coords = FxHashMap::<usize, Vec2i>::with_capacity(neighbors.len());
    coords.insert(*init, Vec2i::new(0, 0));
    coords.insert(*n1, Vec2i::new(1, 0));
    coords.insert(*n2, Vec2i::new(0, 1));

    // nodes we have visited
    let mut visited = FxHashSet::<usize>::with_capacity(neighbors.len());

    let anchors = [*init, *n1, *n2];
    let mut queue = VecDeque::<usize>::from([*init]);

    while let Some(cur) = queue.pop_front() {
        if !visited.insert(cur) {
            continue;
        }

        let adj = &neighbors[&cur];
        let mut q = coords[&cur];

        if adj.len() < 4 && !anchors.contains(&cur) {
            if q.x() == 0 {
                *q.y_mut() += 1;
            }
            if q.y() == 0 {
                *q.x_mut() += 1;
            }
        }

        coords.insert(cur, q);

        for &n in adj {
            if visited.contains(&n) {
                continue;
            }
            let next = coords.entry(n).or_default();
            *next = next.cwise_max(&q);

            queue.push_back(n);
        }
    }

    let q1 = coords[&1];
    let q2 = coords[&2];
    let q3 = coords[&3];
    let qt = coords[&target];

    // affine interpolation
    //  pk = p0 + M qk   for k = 1,2,3
    //
    //  Pose qt - q1 = A (q2 - q1) + B (q3 - q1)
    //
    //     A = (qt - q1) x (q3 - q1) / (q2 - q1) x (q3 - q1)
    //     B = (q2 - q1) x (qt - q1) / (q2 - q1) x (q3 - q1)
    //
    // Because of triangle correspondence pt - p1 = A * (p2 - p1) + B * (p3 - p1)

    let alpha = (qt - q1).cross(q3 - q1);
    let beta = (q2 - q1).cross(qt - q1);

    let pt = p1 + ((p2 - p1) * alpha + (p3 - p1) * beta) / ((q2 - q1).cross(q3 - q1));

    Answer::NumberPair(pt.x(), pt.y())
}

pub fn part_b(input: &str) -> Answer {
    solve_b(
        input,
        2026,
        Vec2i::new(47, 30),
        Vec2i::new(29, 59),
        Vec2i::new(56, 35),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const TEST_INPUT: &str = indoc! {"
        7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3
    "};

    #[test]
    fn test_part_a() {
        let result = part_a(TEST_INPUT);
        assert_eq!(result, Answer::Number(6));
    }

    #[test]
    fn test_part_b() {
        let result = solve_b(
            TEST_INPUT,
            7,
            Vec2i::new(11, 20),
            Vec2i::new(10, 22),
            Vec2i::new(12, 20),
        );
        assert_eq!(result, Answer::NumberPair(12, 22));
    }

    #[test]
    #[ignore]
    fn test_real_input() {
        crate::check_real_input(2026, 6, Answer::Number(1591), Answer::NumberPair(43, 53));
    }
}
