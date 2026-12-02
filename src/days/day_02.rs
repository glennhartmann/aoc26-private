use std::io::Write;

use aoclib_rs::{prep_io, printwriteln};

#[derive(Clone, Copy)]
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

    let mut curr = Waypoint::Red;
    let mut dist: i64 = 0;
    for c in contents[0].chars() {
        let instr = Waypoint::try_from(c).unwrap();
        dist += curr.distance(instr);
        curr = instr;
    }

    printwriteln!(writer, "{}", dist).unwrap();
}
