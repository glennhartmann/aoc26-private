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

    fn next_dir_border(dir: Dir4, neighbours: usize) -> Dir4 {
        if neighbours != 2 {
            return dir;
        }

        dir.rotate_right_90()
    }

    fn get_layout_neighbours_so_far(
        layout: &[Vec<Option<i64>>],
        outside_p: Point2d<usize>,
    ) -> HashSet<i64> {
        let mut neighbours_so_far = HashSet::new();
        Dir4::iter_valid_usizes_deltas(
            (outside_p.x(), outside_p.y()),
            (layout[0].len(), layout.len()),
        )
        .for_each(|(x, y)| {
            let v = layout[y][x];
            if let Some(v) = v {
                neighbours_so_far.insert(v);
            }
        });
        neighbours_so_far
    }

    fn next_dir_inner(dir: Dir4, next_of_curr: Option<i64>) -> Dir4 {
        if next_of_curr.is_some() {
            dir.rotate_right_90()
        } else {
            dir
        }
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

    fn lay_out_border(&self, layout: &mut [Vec<Option<i64>>], corner: i64) {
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
            let neighbour_neighbours = self.get(neighbour).unwrap();
            if neighbour_neighbours.len() < 4 {
                let Some(prev) = prev else {
                    return (
                        *neighbour,
                        Self::next_dir_border(dir, neighbour_neighbours.len()),
                    );
                };

                if *neighbour != prev {
                    return (
                        *neighbour,
                        Self::next_dir_border(dir, neighbour_neighbours.len()),
                    );
                }
            }
        }

        panic!("next border neighbour not found");
    }

    fn lay_out_inner(&self, layout: &mut [Vec<Option<i64>>]) {
        for i in 1..=(layout.len() / 2) {
            let outside_p = Point2d::new(i, i - 1);
            let corner = self.get_inner_corner(layout, outside_p);
            if self.lay_out_inner_ring(layout, Point2d::new(i, i), corner) {
                break;
            }
        }
    }

    fn get_inner_corner(&self, layout: &[Vec<Option<i64>>], outside_p: Point2d<usize>) -> i64 {
        let outside_v = layout[outside_p.y()][outside_p.x()].unwrap();
        let layout_neighbours_so_far = Self::get_layout_neighbours_so_far(layout, outside_p);
        let outside_neighbours = self.get(&outside_v).unwrap();
        for node in outside_neighbours {
            if !layout_neighbours_so_far.contains(node) {
                return *node;
            }
        }
        panic!("couldn't find inner corner");
    }

    fn lay_out_inner_ring(
        &self,
        layout: &mut [Vec<Option<i64>>],
        initial_p: Point2d<usize>,
        corner: i64,
    ) -> bool {
        let mut dir = Dir4::Right;
        let mut curr_p = initial_p.clone();
        let mut curr_v = corner;
        loop {
            layout[curr_p.y()][curr_p.x()] = Some(curr_v);

            if curr_p.x() == layout[0].len() / 2 && curr_p.y() == layout.len() / 2 {
                return true;
            }

            let (outside_prev_x, outside_prev_y) = dir
                .rotate_left_90()
                .apply_delta_to_usizes((curr_p.x(), curr_p.y()));
            let outside_prev = layout[outside_prev_y][outside_prev_x].unwrap();

            let (next_x, next_y) = dir.apply_delta_to_usizes((curr_p.x(), curr_p.y()));
            curr_p = Point2d::new(next_x, next_y);

            if curr_p == initial_p {
                return false;
            }

            let (outside_curr_x, outside_curr_y) = dir
                .rotate_left_90()
                .apply_delta_to_usizes((curr_p.x(), curr_p.y()));
            let outside_curr = layout[outside_curr_y][outside_curr_x].unwrap();

            let (next_of_curr_x, next_of_curr_y) =
                dir.apply_delta_to_usizes((curr_p.x(), curr_p.y()));
            let next_of_curr = layout[next_of_curr_y][next_of_curr_x];

            let (next_v, next_dir) = self.next_inner_ring_neighbour(
                curr_v,
                outside_prev,
                outside_curr,
                next_of_curr,
                dir,
            );
            (curr_v, dir) = (next_v, next_dir);
        }
    }

    fn next_inner_ring_neighbour(
        &self,
        curr: i64,
        outside: i64,
        outside_next: i64,
        next_of_curr: Option<i64>,
        dir: Dir4,
    ) -> (i64, Dir4) {
        let curr_neighbours = self.get(&curr).unwrap();
        let outside_next_neighbours = self.get(&outside_next).unwrap();
        for neighbour in curr_neighbours.iter() {
            if *neighbour != outside && outside_next_neighbours.contains(neighbour) {
                return (*neighbour, Self::next_dir_inner(dir, next_of_curr));
            }
        }

        panic!("next inner ring neighbour not found");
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

    part1(&mut writer, &v);
    part2(&mut writer, &v);
}

fn part1<W: Write>(writer: &mut BufWriter<W>, v: &[Vec<Option<i64>>]) {
    let middle = v[v.len() / 2][v[0].len() / 2];
    printwriteln!(writer, "{}", middle.unwrap()).unwrap();
}

fn part2<W: Write>(writer: &mut BufWriter<W>, v: &[Vec<Option<i64>>]) {
    let mut v = v.to_owned();

    let mut check = |v: &Vec<Vec<Option<i64>>>| {
        let p1 = position_2d(v, |e| *e == Some(1)).unwrap();
        let (dx, dy) = (47usize.checked_sub(p1.0), 30usize.checked_sub(p1.1));
        let Some(dx) = dx else {
            return;
        };
        let Some(dy) = dy else {
            return;
        };
        if validate(v, dx, dy) {
            let p = position_2d(v, |e| *e == Some(2026)).unwrap();
            printwriteln!(writer, "{},{}", p.0 + dx, p.1 + dy).unwrap();
        }
    };
    for _ in 0..4 {
        check(&v);
        v = rotate(&v);
    }
    v = flip(&v);
    for _ in 0..4 {
        check(&v);
        v = rotate(&v);
    }
}

fn validate(v: &[Vec<Option<i64>>], dx: usize, dy: usize) -> bool {
    let expected = [
        ((29usize.checked_sub(dx), 59usize.checked_sub(dy)), 2),
        ((56usize.checked_sub(dx), 35usize.checked_sub(dy)), 3),
    ];
    for ((x, y), i) in expected.iter() {
        let Some(x) = x else {
            return false;
        };
        let Some(y) = y else {
            return false;
        };
        if *x >= v[0].len() || *y >= v.len() || v[*y][*x] != Some(*i) {
            return false;
        }
    }
    true
}

fn rotate(v: &[Vec<Option<i64>>]) -> Vec<Vec<Option<i64>>> {
    let mut r = vec![vec![None; v[0].len()]; v.len()];

    for i in 0..v.len() {
        for j in 0..v[0].len() {
            r[j][i] = v[i][j];
        }
    }

    flip(&r)
}

fn flip(v: &[Vec<Option<i64>>]) -> Vec<Vec<Option<i64>>> {
    let mut r = Vec::new();
    for i in (0..v.len()).rev() {
        r.push(v[i].clone());
        if i == 0 {
            break;
        }
    }
    r
}
