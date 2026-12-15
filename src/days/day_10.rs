use aoc26::{DijkstrableGrid, DijkstrableItem};

use char_enum_derive::CharEnum;

use std::{
    fmt,
    io::{BufWriter, Write},
};

use aoclib_rs::{dijkstra::Dijkstrable, point::Point2d, prep_io, printwriteln};

#[derive(Clone, Copy, Debug, Eq, PartialEq, CharEnum)]
enum Tile {
    #[char('.')]
    Path,

    #[char('#')]
    Crystal,

    #[char('@')]
    Robot,

    #[char('S')]
    Shelter,
}

#[derive(Clone, Debug, Eq, PartialEq, derive_more::Deref, derive_more::DerefMut)]
struct Region(DijkstrableGrid<Tile, i64>);

impl Region {
    fn get_dist_sum(&mut self) -> i64 {
        let robots = self.get_robot_positions();
        robots.iter().map(|r| self.get_dist_for_robot(r)).sum()
    }

    fn get_robot_positions(&self) -> Vec<Point2d<usize>> {
        let mut v = Vec::new();

        self.iter().enumerate().for_each(|(y, row)| {
            Self::get_robot_positions_in_row(y, row, &mut v);
        });

        v
    }

    fn get_robot_positions_in_row(
        y: usize,
        row: &[DijkstrableItem<Tile, i64>],
        v: &mut Vec<Point2d<usize>>,
    ) {
        let mut prev_pos = 0;
        let mut it = row.iter();
        loop {
            let pos = it.position(|tile| tile.item == Tile::Robot);
            let Some(pos) = pos else {
                break;
            };
            v.push(Point2d::new(prev_pos + pos, y));
            prev_pos = prev_pos + pos + 1;
        }
    }

    fn get_dist_for_robot(&mut self, r: &Point2d<usize>) -> i64 {
        self.reset();
        let bounds = (self.width(), self.height());
        self.dijkstra((r.x(), r.y()), 0, bounds);
        for row in self.iter() {
            let mut it = row.iter();
            loop {
                let shelter = it.find(|tile| tile.item == Tile::Shelter);
                let Some(shelter) = shelter else {
                    break;
                };

                if let Some(dist) = shelter.dist {
                    return dist;
                }
            }
        }

        panic!("couldn't find reachable shelter");
    }
}

impl From<&Vec<&str>> for Region {
    fn from(v: &Vec<&str>) -> Self {
        Self(DijkstrableGrid::from(v))
    }
}

#[derive(Debug, derive_more::Deref, derive_more::DerefMut)]
struct Regions(Vec<Region>);

impl Regions {
    fn get_dist_sum_product(&mut self) -> i64 {
        self.iter_mut().map(Region::get_dist_sum).product()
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
                let mut region = Region::from(&v[prev_pos..].to_vec());
                region.set_impossibles(vec![Tile::Crystal]);
                r.push(region);
                break;
            };
            let mut region = Region::from(&v[prev_pos..(prev_pos + pos)].to_vec());
            region.set_impossibles(vec![Tile::Crystal]);
            r.push(region);
            prev_pos = prev_pos + pos + 1;
        }

        r
    }
}

impl fmt::Display for Regions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (r, region) in self.iter().enumerate() {
            write!(f, "{}", **region)?;
            if r < self.len() - 1 {
                writeln!(f)?;
            }
        }
        Ok(())
    }
}

pub fn run(example: bool) {
    let mut contents = String::new();
    let (mut writer, contents) = prep_io(&mut contents, 10, example).unwrap();

    let mut r = Regions::from(&contents);

    part1(&mut writer, &mut r);
}

fn part1<W: Write>(writer: &mut BufWriter<W>, r: &mut Regions) {
    let answer = r.get_dist_sum_product();
    printwriteln!(writer, "{}", answer).unwrap();
}
