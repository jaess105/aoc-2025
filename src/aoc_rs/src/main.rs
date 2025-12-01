use crate::{aoc::aoc_day::AocDayData, days::day1};

mod aoc;

mod days;

fn main() {
    let aocs: Vec<AocDayData> = vec![day1::day1()];

    for aoc in aocs {
        aoc.solve();
    }
}
