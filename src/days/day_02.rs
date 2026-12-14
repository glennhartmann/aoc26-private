use char_enum_derive::CharEnum;

use std::{
    cmp::Ordering,
    collections::HashMap,
    io::{BufWriter, Write},
};

use aoclib_rs::{
    hash_map::histogram::{decrement_and_remove_at_0, histogram},
    option_min_max::OptionMinMax,
    prep_io, printwriteln,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq, CharEnum)]
enum Waypoint {
    #[char('r')]
    Red,

    #[char('o')]
    Orange,

    #[char('y')]
    Yellow,

    #[char('g')]
    Green,

    #[char('b')]
    Blue,

    #[char('v')]
    Violet,
}

const WAYPOINT_COUNT: i64 = 6;

impl Waypoint {
    fn distance(&self, other: Self) -> i64 {
        let diff = (other as i64) - (*self as i64);
        if diff <= 0 {
            diff + WAYPOINT_COUNT
        } else {
            diff
        }
    }
}

pub fn run(example: bool) {
    let mut contents = String::new();
    let (mut writer, contents) = prep_io(&mut contents, 2, example).unwrap();

    part1(&mut writer, contents[0]);
    part2(&mut writer, contents[0]);
}

fn part1<W: Write>(writer: &mut BufWriter<W>, program: &str) {
    let mut curr = Waypoint::Red;
    let mut dist: i64 = 0;
    for c in program.chars() {
        let instr = Waypoint::from(c);
        dist += curr.distance(instr);
        curr = instr;
    }

    printwriteln!(writer, "{}", dist).unwrap();
}

// Arguably we should implement `PartialEq` and `Eq` properly, but it doesn't actually matter for
// this problem.
#[derive(Clone, Copy, PartialEq, Eq)]
struct MaxWaypoint(char, i64);

impl Ord for MaxWaypoint {
    fn cmp(&self, other: &Self) -> Ordering {
        self.1.cmp(&other.1)
    }
}

impl PartialOrd for MaxWaypoint {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn part2<W: Write>(writer: &mut BufWriter<W>, program: &str) {
    let mut hist: HashMap<char, i64> = histogram(program.chars());

    let mut curr = Waypoint::Red;
    let mut dist: i64 = 0;
    while !hist.is_empty() {
        let mut max: OptionMinMax<MaxWaypoint> = OptionMinMax::NONE;
        for c in hist.keys() {
            let opt = Waypoint::from(*c);
            max = max.max(MaxWaypoint(*c, curr.distance(opt)));
        }

        let max = max.unwrap();
        curr = Waypoint::from(max.0);
        dist += max.1;

        decrement_and_remove_at_0(&mut hist, &max.0).unwrap();
    }

    printwriteln!(writer, "{}", dist).unwrap();
}
