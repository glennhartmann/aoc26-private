use crate::dijkstra::{Dijkstrable, PqElement};

use std::{
    collections::{HashMap, HashSet},
    io::{BufWriter, Write},
};

use aoclib_rs::{prep_io, printwriteln};

// Adjacency list - map from node to a set of its neighbours. The value also includes an
// `Option<i64>` which represents the distance from a starting point, for use in Dijkstra's
// algorithm.
#[derive(Debug, derive_more::Deref, derive_more::DerefMut)]
struct Graph(HashMap<i64, (HashSet<i64>, Option<i64>)>);

impl Graph {
    fn parse_line(line: &str) -> (i64, Vec<i64>) {
        let s: Vec<&str> = line.split("-").collect();
        if s.len() != 2 {
            panic!("invalid input");
        }

        let src: i64 = s[0].parse().unwrap();
        let dst: Vec<i64> = s[1].split(",").map(|i| i.parse().unwrap()).collect();

        (src, dst)
    }

    fn add_line(&mut self, line: &str) {
        let (node, neighbours) = Self::parse_line(line);
        neighbours.iter().for_each(|n| {
            self.add_neighbour_one_way(node, *n);
            self.add_neighbour_one_way(*n, node);
        });
    }

    fn add_neighbour_one_way(&mut self, a: i64, b: i64) {
        self.entry(a)
            .and_modify(|(e, _)| {
                e.insert(b);
            })
            .or_insert((HashSet::from([b]), None));
    }

    fn reset_dists(&mut self) {
        self.iter_mut().for_each(|(_, (_, d))| *d = None);
    }
}

impl From<&Vec<&str>> for Graph {
    fn from(v: &Vec<&str>) -> Self {
        let mut g = Self(HashMap::new());
        v.iter().for_each(|line| g.add_line(line));
        g
    }
}

impl Dijkstrable for Graph {
    type Point = i64;
    type Bounds = ();
    type Dist = i64;
    type PQE = PqElement<Self::Point, Self::Dist>;

    fn neighbours(
        &self,
        p: Self::Point,
        _: Self::Bounds,
    ) -> impl Iterator<Item = (Self::Point, Self::Dist)> {
        self.get(&p).unwrap().0.iter().map(|n| (*n, 1))
    }

    fn is_impossible(&self, _: Self::Point) -> bool {
        false
    }

    fn dist(&self, p: Self::Point) -> Option<Self::Dist> {
        self.get(&p).unwrap().1
    }

    fn set_dist(&mut self, p: Self::Point, d: Option<Self::Dist>) {
        let (neighbours, _) = self.get(&p).unwrap();
        let neighbours = neighbours.clone();
        self.insert(p, (neighbours, d));
    }
}

pub fn run(example: bool) {
    let mut contents = String::new();
    let (mut writer, contents) = prep_io(&mut contents, 6, example).unwrap();

    let mut g = Graph::from(&contents);

    part1(&mut writer, &mut g);
}

fn part1<W: Write>(writer: &mut BufWriter<W>, g: &mut Graph) {
    let middle = find_middle(g);
    printwriteln!(writer, "{}", middle).unwrap();
}

fn find_middle(g: &mut Graph) -> i64 {
    let corners = find_corners(g);

    let keys: Vec<i64> = g.keys().map(|n| *n).collect();
    for n in keys {
        if is_middle(g, n, &corners) {
            return n;
        }
    }

    panic!("middle not found");
}

fn find_corners(g: &Graph) -> Vec<i64> {
    let mut corners = Vec::new();

    g.iter().for_each(|(node, (neighbours, _))| {
        if neighbours.len() == 2 {
            corners.push(*node);
        }
    });

    if corners.len() != 4 {
        panic!("found {} corners (need 4)", corners.len());
    }

    corners
}

fn is_middle(g: &mut Graph, n: i64, corners: &Vec<i64>) -> bool {
    g.dijkstra(n, 0, ());

    let mut middle = true;
    let desired_dist = g.dist(corners[0]);
    for c in corners[1..].iter() {
        if g.dist(*c) != desired_dist {
            middle = false;
            break;
        }
    }

    g.reset_dists();

    middle
}
