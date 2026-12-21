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
