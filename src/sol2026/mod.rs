use crate::Solutions;

pub mod day_01;
pub mod day_02;
pub mod day_03;
pub mod day_04;
pub mod day_05;
pub mod day_06;
pub mod day_07;
pub mod day_08;
pub mod day_09;
pub mod day_10;
pub mod day_11;
pub mod day_12;

pub const ALL: &[Solutions] = &[
    register_day!(day_01),
    register_day!(day_02),
    register_day!(day_03),
    register_day!(day_04),
    register_day!(day_05),
    register_day!(day_06),
    register_day!(day_07),
    register_day!(day_08),
    register_day!(day_09),
    register_day!(day_10),
    register_day!(day_11),
    register_day!(day_12),
];
