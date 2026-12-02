use std::{
    cmp::Ordering,
    collections::HashMap,
    io::{BufWriter, Write},
};

use aoclib_rs::{histogram, option_min_max::OptionMinMax, prep_io, printwriteln};

#[derive(Clone, Copy, Debug)]
enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,

    Count = 6,
}

impl Waypoint {
    fn distance(&self, other: Self) -> i64 {
        let diff = (other as i64) - (*self as i64);
        if diff <= 0 {
            diff + (Waypoint::Count as i64)
        } else {
            diff
        }
    }
}

impl TryFrom<char> for Waypoint {
    type Error = &'static str;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Waypoint::Red),
            'o' => Ok(Waypoint::Orange),
            'y' => Ok(Waypoint::Yellow),
            'g' => Ok(Waypoint::Green),
            'b' => Ok(Waypoint::Blue),
            'v' => Ok(Waypoint::Violet),
            _ => Err("invalid waypoint"),
        }
    }
}

pub fn run(example: bool) {
    let mut contents = String::new();
    let (mut writer, contents) = prep_io(&mut contents, 2, example).unwrap();

    part1(&mut writer, &contents[0]);
    part2(&mut writer, &contents[0]);
}

fn part1<W: Write>(writer: &mut BufWriter<W>, program: &str) {
    let mut curr = Waypoint::Red;
    let mut dist: i64 = 0;
    for c in program.chars() {
        let instr = Waypoint::try_from(c).unwrap();
        dist += curr.distance(instr);
        curr = instr;
    }

    printwriteln!(writer, "{}", dist).unwrap();
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
        for (c, _) in hist.iter() {
            let opt = Waypoint::try_from(*c).unwrap();
            max = max.max(MaxWaypoint(*c, curr.distance(opt)));
        }

        let max = max.unwrap();
        curr = Waypoint::try_from(max.0).unwrap();
        dist += max.1;

        let max_quantity = hist.get(&max.0).unwrap();
        if *max_quantity == 1 {
            hist.remove(&max.0);
        } else {
            hist.insert(max.0, max_quantity - 1);
        }
    }

    printwriteln!(writer, "{}", dist).unwrap();
}
