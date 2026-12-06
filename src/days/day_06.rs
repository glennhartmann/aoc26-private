use std::{
    collections::{HashMap, HashSet},
    io::{BufWriter, Write},
};

use aoclib_rs::{
    dir::{Dir4, Direction},
    point::Point2d,
    position_2d, prep_io, printwriteln,
};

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

    fn next_dir(dir: Dir4, neighbours: usize) -> Dir4 {
        if neighbours != 2 {
            return dir;
        }

        dir.rotate_right_90()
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

    fn lay_out(&self) -> Vec<Vec<Option<i64>>> {
        let dimens = self.len().isqrt();
        let mut layout = vec![vec![None; dimens]; dimens];

        let corner = self.find_corner();
        self.lay_out_border(&mut layout, corner);

        self.lay_out_inner(&mut layout);

        layout
    }

    fn find_corner(&self) -> i64 {
        for (node, neighbours) in self.iter() {
            if neighbours.len() == 2 {
                return *node;
            }
        }
        panic!("couldn't find a corner");
    }

    fn lay_out_border(&self, layout: &mut Vec<Vec<Option<i64>>>, corner: i64) {
        let initial_p = Point2d::new(0, 0);
        let mut dir = Dir4::Right;
        let mut curr_p = initial_p.clone();
        let mut curr_v = corner;
        let mut prev_v = None;
        loop {
            layout[curr_p.y()][curr_p.x()] = Some(curr_v);

            let (next_x, next_y) = dir.apply_delta_to_usizes((curr_p.x(), curr_p.y()));
            curr_p = Point2d::new(next_x, next_y);

            if curr_p == initial_p {
                break;
            }

            let (next_v, next_dir) = self.next_border_neighbour(curr_v, prev_v, dir);
            (prev_v, curr_v, dir) = (Some(curr_v), next_v, next_dir);
        }
    }

    fn next_border_neighbour(&self, curr: i64, prev: Option<i64>, dir: Dir4) -> (i64, Dir4) {
        let curr_neighbours = self.get(&curr).unwrap();
        for neighbour in curr_neighbours.iter() {
            let neighbour_neighbours = self.get(&neighbour).unwrap();
            if neighbour_neighbours.len() < 4 {
                let Some(prev) = prev else {
                    return (*neighbour, Self::next_dir(dir, neighbour_neighbours.len()));
                };

                if *neighbour != prev {
                    return (*neighbour, Self::next_dir(dir, neighbour_neighbours.len()));
                }
            }
        }

        panic!("next border neighbour not found");
    }

    fn lay_out_inner(&self, layout: &mut Vec<Vec<Option<i64>>>) {
        for i in 1..=(layout.len() / 2) {
            let above_p = Point2d::new(i, i - 1);
            let corner = self.get_inner_corner(layout, above_p);
            if self.lay_out_inner_ring(layout, Point2d::new(i, i), corner) {
                break;
            }
        }
    }

    fn get_inner_corner(&self, layout: &Vec<Vec<Option<i64>>>, above_p: Point2d<usize>) -> i64 {
        let above_v = layout[above_p.y()][above_p.x()].unwrap();
        println!("above_p: {:?}; above_v: {:?}", above_p, above_v);
        let layout_neighbours_so_far = Self::get_layout_neighbours_so_far(layout, above_p);
        let above_neighbours = self.get(&above_v).unwrap();
        for node in above_neighbours {
            if !layout_neighbours_so_far.contains(node) {
                return *node;
            }
        }
        panic!("couldn't find inner corner");
    }

    fn get_layout_neighbours_so_far(
        layout: &Vec<Vec<Option<i64>>>,
        above_p: Point2d<usize>,
    ) -> HashSet<i64> {
        let mut neighbours_so_far = HashSet::new();
        Dir4::iter_valid_usizes_deltas((above_p.x(), above_p.y()), (layout[0].len(), layout.len()))
            .for_each(|(x, y)| {
                let v = layout[y][x];
                if let Some(v) = v {
                    neighbours_so_far.insert(v);
                }
            });
        neighbours_so_far
    }

    fn lay_out_inner_ring(
        &self,
        layout: &mut Vec<Vec<Option<i64>>>,
        initial_p: Point2d<usize>,
        corner: i64,
    ) -> bool {
        println!("inital_p: {:?}; initial_v: {:?}", initial_p, corner);
        let mut dir = Dir4::Right;
        let mut curr_p = initial_p.clone();
        let mut curr_v = corner;
        let mut prev_v = None;
        loop {
            layout[curr_p.y()][curr_p.x()] = Some(curr_v);

            if curr_p.x() == layout[0].len() / 2 && curr_p.y() == layout.len() / 2 {
                return true;
            }

            let (above_prev_x, above_prev_y) = dir
                .rotate_left_90()
                .apply_delta_to_usizes((curr_p.x(), curr_p.y()));
            let above_prev = layout[above_prev_y][above_prev_x].unwrap();

            let (next_x, next_y) = dir.apply_delta_to_usizes((curr_p.x(), curr_p.y()));
            curr_p = Point2d::new(next_x, next_y);
            println!("next_p: {:?}", curr_p);

            if curr_p == initial_p {
                return false;
            }

            let (above_curr_x, above_curr_y) = dir
                .rotate_left_90()
                .apply_delta_to_usizes((curr_p.x(), curr_p.y()));
            let above_curr = layout[above_curr_y][above_curr_x].unwrap();

            let (next_of_curr_x, next_of_curr_y) =
                dir.apply_delta_to_usizes((curr_p.x(), curr_p.y()));
            let next_of_curr = layout[next_of_curr_y][next_of_curr_x];

            let (next_v, next_dir) = self.next_inner_border_neighbour(
                curr_v,
                above_prev,
                above_curr,
                next_of_curr,
                prev_v,
                dir,
            );
            println!("next_v: {:?}; next_dir: {:?}", next_v, next_dir);
            (prev_v, curr_v, dir) = (Some(curr_v), next_v, next_dir);
        }
    }

    fn next_inner_border_neighbour(
        &self,
        curr: i64,
        above: i64,
        above_next: i64,
        next_of_curr: Option<i64>,
        prev: Option<i64>,
        dir: Dir4,
    ) -> (i64, Dir4) {
        let curr_neighbours = self.get(&curr).unwrap();
        let above_next_neighbours = self.get(&above_next).unwrap();
        for neighbour in curr_neighbours.iter() {
            // not good enough - `above` is a neighbour and a neighbour of `above_next`
            if *neighbour != above && above_next_neighbours.contains(neighbour) {
                return (*neighbour, Self::next_dir_inner(dir, next_of_curr));
            }
        }

        panic!("next inner border neighbour not found");
    }

    fn next_dir_inner(dir: Dir4, next_of_curr: Option<i64>) -> Dir4 {
        if next_of_curr.is_some() {
            dir.rotate_right_90()
        } else {
            dir
        }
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
    println!("{:?}", v);

    part1(&mut writer, &v);
    part2(&mut writer, &v);
}

fn part1<W: Write>(writer: &mut BufWriter<W>, v: &[Vec<Option<i64>>]) {
    let middle = v[v.len() / 2][v[0].len() / 2];
    printwriteln!(writer, "{}", middle.unwrap()).unwrap();
}

fn part2<W: Write>(writer: &mut BufWriter<W>, v: &Vec<Vec<Option<i64>>>) {
    let mut v = v.clone();
    for _ in 0..4 {
        if validate(&v) {
            println!("yes");
            let p = position_2d(&v, |e| *e == Some(2026)).unwrap();
            printwriteln!(writer, "{},{}", p.0, p.1).unwrap();
        } else {
            println!("no");
            let p1 = position_2d(&v, |e| *e == Some(1)).unwrap();
            let p2 = position_2d(&v, |e| *e == Some(2)).unwrap();
            let p3 = position_2d(&v, |e| *e == Some(3)).unwrap();
            println!(
                "1: {},{}; 2: {},{}; 3: {},{}",
                p1.0, p1.1, p2.0, p2.1, p3.0, p3.1
            );
        }
        v = rotate(&v);
    }
    v = flip(&v);
    for _ in 0..4 {
        if validate(&v) {
            println!("yes");
            let p = position_2d(&v, |e| *e == Some(2026)).unwrap();
            printwriteln!(writer, "{},{}", p.0, p.1).unwrap();
        } else {
            println!("no");
            let p1 = position_2d(&v, |e| *e == Some(1)).unwrap();
            let p2 = position_2d(&v, |e| *e == Some(2)).unwrap();
            let p3 = position_2d(&v, |e| *e == Some(3)).unwrap();
            println!(
                "1: {},{}; 2: {},{}; 3: {},{}",
                p1.0, p1.1, p2.0, p2.1, p3.0, p3.1
            );
        }
        v = rotate(&v);
    }
}

fn validate(v: &Vec<Vec<Option<i64>>>) -> bool {
    //let expected = [((47, 30), 1), ((29, 59), 2), ((56, 35), 3)];
    let expected = [((27, 4), 1), ((9, 33), 2), ((36, 9), 3)];
    for ((x, y), i) in expected.iter() {
        if *x >= v[0].len() || *y >= v.len() {
            return false;
        }
        if v[*y][*x] != Some(*i) {
            println!("v[y][x] = {}", v[*y][*x].unwrap());
            return false;
        }
    }
    true
}

fn rotate(v: &Vec<Vec<Option<i64>>>) -> Vec<Vec<Option<i64>>> {
    let mut r = vec![vec![None; v[0].len()]; v.len()];

    for i in 0..v.len() {
        for j in 0..v[0].len() {
            r[j][i] = v[i][j];
        }
    }

    flip(&r)
}

fn flip(v: &Vec<Vec<Option<i64>>>) -> Vec<Vec<Option<i64>>> {
    let mut r = Vec::new();
    let mut i = v.len() - 1;
    loop {
        r.push(v[i].clone());
        if i == 0 {
            break;
        }
        i -= 1;
    }
    r
}
