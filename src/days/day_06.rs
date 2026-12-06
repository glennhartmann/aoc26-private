use std::{
    collections::{HashMap, HashSet},
    io::{BufWriter, Write},
};

use aoclib_rs::{prep_io, printwriteln};

// Adjacency list - map from node to a set of its neighbours.
#[derive(Debug, derive_more::Deref, derive_more::DerefMut)]
struct Graph(HashMap<i64, HashSet<i64>>);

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
            .and_modify(|e| {
                e.insert(b);
            })
            .or_insert(HashSet::from([b]));
    }
}

impl From<&Vec<&str>> for Graph {
    fn from(v: &Vec<&str>) -> Self {
        let mut g = Self(HashMap::new());
        v.iter().for_each(|line| g.add_line(line));
        g
    }
}

pub fn run(example: bool) {
    let mut contents = String::new();
    let (mut writer, contents) = prep_io(&mut contents, 6, example).unwrap();

    let g = Graph::from(&contents);
    let v = g.lay_out();

    part1(&mut writer, &g);
}

fn part1<W: Write>(writer: &mut BufWriter<W>, g: &Graph) {
    let middle = 0; // TODO
    printwriteln!(writer, "{}", middle).unwrap();
}

fn part2<W: Write>(writer: &mut BufWriter<W>, g: &Graph) {}

fn find_corners(g: &Graph) -> Vec<i64> {
    let mut corners = Vec::new();

    g.iter().for_each(|(node, neighbours)| {
        if neighbours.len() == 2 {
            corners.push(*node);
        }
    });

    if corners.len() != 4 {
        panic!("found {} corners (need 4)", corners.len());
    }

    corners
}
