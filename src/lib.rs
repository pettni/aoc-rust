use std::borrow::Cow;
use std::fmt;
use std::path::PathBuf;

pub mod container;
pub mod dir;
pub mod dsa;
pub mod hash;
pub mod heap;
pub mod ival;
pub mod lineq;
pub mod map2d;
pub mod math;
pub mod matrix;
pub mod parsing;
pub mod sol2024;
pub mod sol2025;
pub mod sol2026;
pub mod trie;
pub mod vector;

#[derive(Debug, PartialEq, Default)]
pub enum Answer {
    #[default]
    Unimplemented,
    Number(i64),
    NumberPair(i64, i64),
    String(Cow<'static, str>),
}

impl fmt::Display for Answer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Answer::Number(n) => n.fmt(f),
            Answer::NumberPair(n1, n2) => write!(f, "{},{}", n1, n2),
            Answer::String(s) => s.fmt(f),
            Answer::Unimplemented => "Unimplemented".fmt(f),
        }
    }
}

pub type Solutions = (fn(&str) -> Answer, fn(&str) -> Answer);

pub fn get_default_data_path(year: u32, day: u32) -> PathBuf {
    PathBuf::from(format!("data_{}/{:02}.txt", year, day))
}

pub const YEARS: &[(u32, &[Solutions])] = &[
    (2024, sol2024::ALL),
    (2025, sol2025::ALL),
    (2026, sol2026::ALL),
];

pub fn get_solutions(year: u32, day: u32) -> Solutions {
    let year_sols = YEARS
        .iter()
        .find_map(|&(y, s)| (y == year).then_some(s))
        .unwrap_or_else(|| panic!("Invalid year {}", year));
    return *year_sols
        .get(day as usize - 1)
        .unwrap_or_else(|| panic!("Invalid year-day {}-{}", year, day));
}

#[cfg(test)]
fn check_real_input(year: u32, day: u32, expected_a: Answer, expected_b: Answer) {
    let path = get_default_data_path(year, day);
    let input = std::fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("Couldn't read {}: {err}", path.display()));
    let (part_a, part_b) = get_solutions(year, day);
    assert_eq!(part_a(&input), expected_a, "{year} day {day} part A");
    assert_eq!(part_b(&input), expected_b, "{year} day {day} part B");
}
