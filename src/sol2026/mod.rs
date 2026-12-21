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

pub mod day_xx;

pub const ALL: [Solutions; 12] = [
    (day_01::part_a, day_01::part_b),
    (day_02::part_a, day_02::part_b),
    (day_03::part_a, day_03::part_b),
    (day_04::part_a, day_04::part_b),
    (day_05::part_a, day_05::part_b),
    (day_06::part_a, day_06::part_b),
    (day_07::part_a, day_07::part_b),
    (day_08::part_a, day_08::part_b),
    (day_09::part_a, day_09::part_b),
    (day_10::part_a, day_10::part_b),
    (day_11::part_a, day_11::part_b),
    (day_12::part_a, day_12::part_b),
];

#[cfg(test)]
mod tests {
    use crate::get_default_data_path;
    use std::{borrow::Cow, fs, path::PathBuf};

    use super::*;
    use crate::Answer;

    #[rustfmt::skip]
    const ANSWERS: [(Answer, Answer); 12] = [
        /* day 01 */ (Answer::Number(99912526), Answer::Number(544753692)),
        /* day 02 */ (Answer::Number(3625), Answer::Number(6007)),
        /* day 03 */ (Answer::Number(405), Answer::Number(2433)),
        /* day 04 */ (Answer::Number(8101), Answer::Number(1628)),
        /* day 05 */ (Answer::Number(23672), Answer::Number(40676585)),
        /* day 06 */ (Answer::Number(1591), Answer::NumberPair(43,53)),
        /* day 07 */ (Answer::NumberPair(11331,11094), Answer::NumberPair(19932,13975)),
        /* day 08 */ (Answer::String(Cow::Borrowed("sjgdckfjgdpsdcsj")), Answer::String(Cow::Borrowed("psgcdpskfjjscdps"))),
        /* day 09 */ (Answer::Number(8023509727), Answer::Number(8776825166)),
        /* day 10 */ (Answer::Number(69670379520), Answer::Number(1369728000)),
        /* day 11 */ (Answer::Number(314247458), Answer::Number(163293104111616)),
        /* day 12 */ (Answer::Number(797942033276968), Answer::Unimplemented),
        /* day XX  (Answer::Unimplemented, Answer::Unimplemented) */
    ];

    #[test]
    #[ignore]
    fn test_all() {
        for day in 1..ALL.len() + 1 {
            let (part_a, part_b) = ALL
                .get(day.saturating_sub(1))
                .unwrap_or_else(|| panic!("Invalid day {}", day));

            let path: PathBuf = get_default_data_path(2026, day as u32);
            let data = fs::read_to_string(&path)
                .unwrap_or_else(|_| panic!("Couldn't open file {:?}", path));

            let (exp_a, exp_b) = &ANSWERS[day - 1];

            let out_a = part_a(data.as_str());
            assert_eq!(out_a, *exp_a);

            let out_b = part_b(data.as_str());
            assert_eq!(out_b, *exp_b);
        }
    }
}
