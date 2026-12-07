use std::{
    collections::HashMap,
    io::{BufWriter, Write},
    sync::LazyLock,
};

use aoclib_rs::{hash_map::explode_sparse_2d_grid, point::Point2d, prep_io, printwriteln};

use regex::Regex;

#[derive(Clone, Debug, PartialEq)]
enum Location {
    Absolute(Point2d<i64>),
    Relative(String, Point2d<i64>),
    Between(String, String),
}

impl Location {
    fn get_abs(&self) -> Point2d<i64> {
        match self {
            Self::Absolute(p) => p.clone(),
            _ => panic!("absolute location not computed"),
        }
    }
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

    let mut locs = Locations::from(&contents);

    part1(&mut writer, &mut locs);
    part2(&mut writer, &mut locs);
}

fn part1<W: Write>(writer: &mut BufWriter<W>, locs: &mut Locations) {
    const SHOVEL: &str = "SHOVEL";

    compute_abs_loc_rec(locs, SHOVEL);
    let abs_loc = locs.get(SHOVEL).unwrap().get_abs();
    printwriteln!(writer, "{},{}", abs_loc.x(), abs_loc.y()).unwrap();
}

fn compute_abs_loc_rec(locs: &mut Locations, node: &str) {
    let Some(loc) = locs.get(node) else {
        return;
    };
    let loc = loc.clone();

    match loc {
        Location::Absolute(_) => {}
        Location::Relative(other, dist) => resolve_relative_loc_rec(locs, node, &other, &dist),
        Location::Between(a, b) => resolve_between_loc_rec(locs, node, &a, &b),
    }
}

fn resolve_relative_loc_rec(locs: &mut Locations, node: &str, other: &str, dist: &Point2d<i64>) {
    compute_abs_loc_rec(locs, other);

    let Some(other) = locs.get(other) else {
        return;
    };
    match other {
        Location::Absolute(p) => {
            let self_p = Point2d::new(p.x() + dist.x(), p.y() + dist.y());
            locs.insert(node.to_string(), Location::Absolute(self_p));
        }
        _ => {}
    }
}

fn resolve_between_loc_rec(locs: &mut Locations, node: &str, a: &str, b: &str) {
    compute_abs_loc_rec(locs, a);
    compute_abs_loc_rec(locs, b);

    let Some(a) = locs.get(a) else {
        return;
    };
    let Some(b) = locs.get(b) else {
        return;
    };
    match (a, b) {
        (Location::Absolute(p1), Location::Absolute(p2)) => {
            let self_p = Point2d::new((p1.x() + p2.x()) / 2, (p1.y() + p2.y()) / 2);
            locs.insert(node.to_string(), Location::Absolute(self_p));
        }
        _ => {}
    }
}

fn part2<W: Write>(writer: &mut BufWriter<W>, locs: &mut Locations) {
    let keys: Vec<String> = locs.keys().map(|s| s.clone()).collect();
    keys.iter()
        .for_each(|node| compute_abs_loc_rec(locs, &node));

    let locs: HashMap<Point2d<usize>, String> = locs
        .iter()
        .map(|(node, loc)| {
            if let Location::Absolute(p) = loc {
                (Point2d::new(p.x() as usize, p.y() as usize), node.clone())
            } else {
                (Point2d::new(0, 0), "".to_string())
            }
        })
        .collect();

    let grid = explode_sparse_2d_grid(&locs, "".to_string());
    grid.iter().for_each(|row| {
        row.iter().for_each(|cell| {
            if cell == "" {
                print!(" ");
            } else {
                print!("X");
            }
        });
        println!();
    });

    //printwriteln!(writer, "{},{}", abs_loc.x(), abs_loc.y()).unwrap();
}
