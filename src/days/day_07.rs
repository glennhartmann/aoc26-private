use std::{
    collections::HashMap,
    io::{BufWriter, Write},
    sync::LazyLock,
};

use aoclib_rs::{point::Point2d, prep_io, printwriteln};

use regex::Regex;

#[derive(Clone, Debug, PartialEq)]
enum Location {
    Absolute(Point2d<i64>),
    Relative(String, Point2d<i64>),
    Between(String, String),
}

#[derive(Debug, derive_more::Deref, derive_more::DerefMut)]
struct Locations(HashMap<String, Location>);

impl From<&Vec<&str>> for Locations {
    fn from(v: &Vec<&str>) -> Self {
        static ABSOLUTE_RE: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"([A-Z]+) is at ([0-9]+),([0-9]+)").unwrap());
        static RELATIVE_RE: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"([A-Z]+) is ([+\-]?[0-9]+),([+\-]?[0-9]+) from ([A-Z]+)").unwrap()
        });
        static BETWEEN_RE: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap());

        let mut m = Self(HashMap::new());
        v.iter().for_each(|s| {
            let (node, loc);
            if let Some(caps) = ABSOLUTE_RE.captures(s) {
                node = caps[1].to_string();
                loc = Location::Absolute(Point2d::new(
                    caps[2].parse().unwrap(),
                    caps[3].parse().unwrap(),
                ));
            } else if let Some(caps) = RELATIVE_RE.captures(s) {
                node = caps[1].to_string();
                loc = Location::Relative(
                    caps[4].to_string(),
                    Point2d::new(caps[2].parse().unwrap(), caps[3].parse().unwrap()),
                );
            } else if let Some(caps) = BETWEEN_RE.captures(s) {
                node = caps[1].to_string();
                loc = Location::Between(caps[2].parse().unwrap(), caps[3].parse().unwrap());
            } else {
                panic!("invalid input");
            }
            m.insert(node, loc);
        });
        m
    }
}

pub fn run(example: bool) {
    let mut contents = String::new();
    let (mut writer, contents) = prep_io(&mut contents, 7, example).unwrap();

    let locs = Locations::from(&contents);
    println!("{:?}", locs);

    part1(&mut writer);
}

fn part1<W: Write>(writer: &mut BufWriter<W>) {
    printwriteln!(writer, "").unwrap();
}
