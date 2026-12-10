use std::{
    fmt,
    io::{BufWriter, Write},
    iter,
};

use aoclib_rs::{
    dijkstra::{Dijkstrable, PqElement},
    dir::{Dir4, Direction},
    point::Point2d,
    prep_io, printwriteln,
};

#[derive(Clone, Debug, PartialEq)]
enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl From<char> for Tile {
    fn from(c: char) -> Self {
        match c {
            '.' => Self::Path,
            '#' => Self::Crystal,
            '@' => Self::Robot,
            'S' => Self::Shelter,
            _ => panic!("invalid input"),
        }
    }
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Tile::Path => write!(f, ".")?,
            Tile::Crystal => write!(f, "#")?,
            Tile::Robot => write!(f, "@")?,
            Tile::Shelter => write!(f, "S")?,
        }
        Ok(())
    }
}

#[derive(Debug, derive_more::Deref, derive_more::DerefMut)]
struct Region(Vec<Vec<(Tile, Option<i64>)>>);

impl Region {
    fn get_dist_sum(&self) -> i64 {
        let robots = self.get_robot_positions();

        robots
            .iter()
            .map(|r| {
                0 // TODO
            })
            .sum()
    }

    fn get_robot_positions(&self) -> Vec<Point2d<usize>> {
        let mut v = Vec::new();

        self.iter().enumerate().for_each(|(y, row)| {
            let mut prev_pos = 0;
            let mut it = row.iter();
            loop {
                let pos = it.position(|(tile, _)| *tile == Tile::Robot);
                let Some(pos) = pos else {
                    break;
                };
                v.push(Point2d::new(prev_pos + pos, y));
                prev_pos = prev_pos + pos + 1;
            }
        });

        v
    }
}

impl From<&[&str]> for Region {
    fn from(v: &[&str]) -> Self {
        Self(
            v.iter()
                .map(|row| row.chars().map(|c| (Tile::from(c), None)).collect())
                .collect(),
        )
    }
}

impl fmt::Display for Region {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.iter() {
            for (tile, _) in row {
                write!(f, "{}", tile)?;
            }
            write!(f, "\n")?;
        }
        Ok(())
    }
}

impl Dijkstrable for Region {
    type Point = (usize, usize);
    type Bounds = (usize, usize);
    type Dist = i64;
    type PQE = PqElement<(usize, usize), i64>;

    fn neighbours(
        &self,
        p: Self::Point,
        b: Self::Bounds,
    ) -> impl Iterator<Item = (Self::Point, Self::Dist)> {
        iter::zip(Dir4::iter_valid_usizes_deltas(p, b), iter::repeat(1))
    }

    fn is_impossible(&self, p: Self::Point) -> bool {
        self.0[p.1][p.0].0 == Tile::Crystal
    }

    fn dist(&self, p: Self::Point) -> Option<Self::Dist> {
        self.0[p.1][p.0].1
    }

    fn set_dist(&mut self, p: Self::Point, dist: Option<Self::Dist>) {
        self.0[p.1][p.0].1 = dist;
    }
}

#[derive(Debug, derive_more::Deref, derive_more::DerefMut)]
struct Regions(Vec<Region>);

impl Regions {
    fn get_dist_sum_product(&self) -> i64 {
        self.iter().map(Region::get_dist_sum).product()
    }
}

impl From<&Vec<&str>> for Regions {
    fn from(v: &Vec<&str>) -> Self {
        let mut r = Self(Vec::new());

        let mut it = v.iter();
        let mut prev_pos = 0;
        loop {
            let pos = it.position(|row| row.is_empty());
            let Some(pos) = pos else {
                r.push(Region::from(&v[prev_pos..]));
                break;
            };
            r.push(Region::from(&v[prev_pos..(prev_pos + pos)]));
            prev_pos = prev_pos + pos + 1;
        }

        r
    }
}

impl fmt::Display for Regions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (r, region) in self.iter().enumerate() {
            write!(f, "{}", region)?;
            if r < self.len() - 1 {
                write!(f, "\n")?;
            }
        }
        Ok(())
    }
}

pub fn run(example: bool) {
    let mut contents = String::new();
    let (mut writer, contents) = prep_io(&mut contents, 10, example).unwrap();

    let r = Regions::from(&contents);

    part1(&mut writer, &r);
}

fn part1<W: Write>(writer: &mut BufWriter<W>, r: &Regions) {
    let answer = r.get_dist_sum_product();
    printwriteln!(writer, "{}", answer).unwrap();
}
