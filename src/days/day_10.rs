use crate::dijkstra::{Dijkstrable, PqElement};

use std::{
    collections::HashMap,
    fmt,
    io::{BufWriter, Write},
    iter,
};

use aoclib_rs::{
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
    fn get_dist_sum(&mut self) -> (i64, Vec<Point2d<usize>>) {
        let robots = self.get_robot_positions();
        let mut shelters = Vec::new();
        (
            robots
                .iter()
                .map(|r| {
                    let (dist, shelter) = self.get_dist_for_robot(r);
                    shelters.push(shelter);
                    dist
                })
                .sum(),
            shelters,
        )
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
        row: &Vec<(Tile, Option<i64>)>,
        v: &mut Vec<Point2d<usize>>,
    ) {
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
    }

    fn get_dist_for_robot(&mut self, r: &Point2d<usize>) -> (i64, Point2d<usize>) {
        self.reset();
        self.dijkstra((r.x(), r.y()), 0, (self[0].len(), self.len()));
        for (y, row) in self.iter().enumerate() {
            let mut it = row.iter().enumerate();
            loop {
                let shelter = it.find(|(_, (tile, _))| *tile == Tile::Shelter);
                let Some((x, shelter)) = shelter else {
                    break;
                };

                if let Some(dist) = shelter.1 {
                    return (dist, Point2d::new(x, y));
                }
            }
        }

        panic!("couldn't find reachable shelter");
    }

    fn reset(&mut self) {
        self.iter_mut()
            .for_each(|row| row.iter_mut().for_each(|(_, dist)| *dist = None));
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
    fn get_dist_sum_product(&mut self) -> (i64, Vec<Vec<Point2d<usize>>>) {
        let mut shelters2 = Vec::new();
        (
            self.iter_mut()
                .map(|region| {
                    let (sum, shelters) = region.get_dist_sum();
                    shelters2.push(shelters);
                    sum
                })
                .product(),
            shelters2,
        )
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

    let mut r = Regions::from(&contents);

    let shelters2 = part1(&mut writer, &mut r);
    part2(&mut writer, &r, &shelters2);
}

fn part1<W: Write>(writer: &mut BufWriter<W>, r: &mut Regions) -> Vec<Vec<Point2d<usize>>> {
    let (answer, shelters2) = r.get_dist_sum_product();
    printwriteln!(writer, "{}", answer).unwrap();
    shelters2
}

#[derive(Clone, Hash, Eq, PartialEq, Debug, derive_more::Deref, derive_more::DerefMut)]
struct CopyableVec<T>(Vec<T>);

struct BroadcastRegion<'a> {
    r: &'a Region,
    s: &'a Vec<Point2d<usize>>,
    d: HashMap<CopyableVec<(usize, usize)>, Option<i64>>,
}

impl<'a> BroadcastRegion<'a> {
    fn new(r: &'a Region, s: &'a Vec<Point2d<usize>>) -> Self {
        Self {
            r,
            s,
            d: HashMap::new(),
        }
    }

    fn is_safe(&self, r: (usize, usize)) -> bool {
        self.r[r.1][r.0].0 != Tile::Crystal
    }

    fn dist(&self) {
        let s: Vec<_> = self.s.iter().map(|p| (p.x(), p.y())).collect();
        let d = self.d.get(&CopyableVec(s)).unwrap();
        println!("{}", d.unwrap());
    }
}

impl<'a> Dijkstrable for BroadcastRegion<'a> {
    type Point = Option<CopyableVec<(usize, usize)>>;
    type Bounds = (usize, usize);
    type Dist = i64;
    type PQE = PqElement<Option<CopyableVec<(usize, usize)>>, i64>;

    fn neighbours(
        &self,
        p: Self::Point,
        _: Self::Bounds,
    ) -> impl Iterator<Item = (Self::Point, Self::Dist)> {
        iter::zip(
            Dir4::iter().map(move |d| {
                let mut at_least_one_good = false;
                let neighbour = Some(CopyableVec(if let Some(p) = &p {
                    p.iter()
                        .map(|r| {
                            let new_r = d.apply_delta_to_usizes((r.0, r.1));
                            if self.is_safe(new_r) {
                                at_least_one_good = true;
                                new_r
                            } else {
                                *r
                            }
                        })
                        .collect::<Vec<_>>()
                } else {
                    panic!("should always be Some() here");
                }));

                if at_least_one_good {
                    neighbour
                } else {
                    None
                }
            }),
            iter::repeat(1),
        )
    }

    fn is_impossible(&self, p: Self::Point) -> bool {
        p.is_none()
    }

    fn dist(&self, p: Self::Point) -> Option<Self::Dist> {
        self.d
            .get(&p.expect("should always be Some() here"))
            .copied()?
    }

    fn set_dist(&mut self, p: Self::Point, dist: Option<Self::Dist>) {
        self.d
            .insert(p.expect("should always be Some() here"), dist);
    }
}

fn part2<W: Write>(writer: &mut BufWriter<W>, r: &Regions, shelters2: &Vec<Vec<Point2d<usize>>>) {
    let mut br: Vec<_> = r
        .iter()
        .enumerate() // TODO: zip
        .map(|(i, region)| BroadcastRegion::new(region, &shelters2[i]))
        .collect();
    br.iter_mut().for_each(|br| {
        let robots: Vec<_> =
            br.r.get_robot_positions()
                .iter()
                .map(|r| (r.x(), r.y()))
                .collect();
        br.dijkstra(Some(CopyableVec(robots)), 0, (0, 0));
        br.dist();
    });
    printwriteln!(writer, "").unwrap();
}
