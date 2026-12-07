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
    /// Parses one line of input into an id and a vector of its neighbours.
    fn parse_line(line: &str) -> (i64, Vec<i64>) {
        let s: Vec<&str> = line.split("-").collect();
        if s.len() != 2 {
            panic!("invalid input");
        }

        let src: i64 = s[0].parse().unwrap();
        let dst: Vec<i64> = s[1].split(",").map(|i| i.parse().unwrap()).collect();

        (src, dst)
    }

    /// Determines which direction to look next for the outer border layout code.
    fn next_dir_border(dir: Dir4, neighbours: usize) -> Dir4 {
        if neighbours != 2 {
            return dir;
        }

        dir.rotate_right_90()
    }

    /// Returns a `HashSet` of the neighbours of `outside_p` that are known so far.
    fn get_layout_neighbours_so_far(
        layout: &[Vec<Option<i64>>],
        outside_p: Point2d<usize>,
    ) -> HashSet<i64> {
        Dir4::iter_valid_usizes_deltas(
            (outside_p.x(), outside_p.y()),
            (layout[0].len(), layout.len()),
        )
        .filter_map(|(x, y)| layout[y][x])
        .collect()
    }

    /// Determines which direction to look next for the inner ring layout code.
    fn next_dir_inner(dir: Dir4, next_of_curr: Option<i64>) -> Dir4 {
        if next_of_curr.is_some() {
            dir.rotate_right_90()
        } else {
            dir
        }
    }

    /// Adds a line of input into the graph.
    fn add_line(&mut self, line: &str) {
        let (node, neighbours) = Self::parse_line(line);
        neighbours.iter().for_each(|n| {
            self.add_neighbour_one_way(node, *n);
            self.add_neighbour_one_way(*n, node);
        });
    }

    /// Adds a single-directional neighbour. Should be called twice because this is not intended to
    /// be a directed graph.
    fn add_neighbour_one_way(&mut self, a: i64, b: i64) {
        self.entry(a)
            .and_modify(|e| {
                e.insert(b);
            })
            .or_insert(HashSet::from([b]));
    }

    /// Lays out the graph into a grid. The result is a grid of `Option<i64>` rather than `i64`
    /// only because it's easier during computation. When this returns, all the `Option`s should be
    /// `Some`s.
    fn lay_out(&self) -> Vec<Vec<Option<i64>>> {
        let dimens = self.len().isqrt();
        let mut layout = vec![vec![None; dimens]; dimens];

        // To start, we find an outer corner, then use it to lay out the outer border of the grid.
        let corner = self.find_corner();
        self.lay_out_border(&mut layout, corner);

        // Then once we have a complete border, we can work inwards.
        self.lay_out_inner(&mut layout);

        layout
    }

    /// Finds an outer corner of the grid. Outer corners are distinguishable because they have only
    /// 2 neighbours. Other parts of the outer border have 3, and inner nodes have 4.
    fn find_corner(&self) -> i64 {
        for (node, neighbours) in self.iter() {
            if neighbours.len() == 2 {
                return *node;
            }
        }
        panic!("couldn't find a corner");
    }

    /// Lays out the rest of the outer border, given an initial corner.
    fn lay_out_border(&self, layout: &mut [Vec<Option<i64>>], corner: i64) {
        let initial_p = Point2d::new(0, 0);
        let mut dir = Dir4::Right;
        let mut curr_p = initial_p.clone();
        let mut curr_v = corner;
        let mut prev_v = None;
        loop {
            layout[curr_p.y()][curr_p.x()] = Some(curr_v);

            // Get the coordinates of the next point in the grid.
            let (next_x, next_y) = dir.apply_delta_to_usizes((curr_p.x(), curr_p.y()));
            curr_p = Point2d::new(next_x, next_y);

            // We've finished going the entire way around the border.
            if curr_p == initial_p {
                break;
            }

            // Find the next neighbour in the border, and decide what direction we should go next.
            let (next_v, next_dir) = self.next_border_neighbour(curr_v, prev_v, dir);
            (prev_v, curr_v, dir) = (Some(curr_v), next_v, next_dir);
        }
    }

    /// Finds the next neighbour in the border, and determine which direction we need to go next.
    fn next_border_neighbour(&self, curr: i64, prev: Option<i64>, dir: Dir4) -> (i64, Dir4) {
        // We start by getting all the neighbours of the current id, and iterating through them.
        let curr_neighbours = self.get(&curr).unwrap();
        for neighbour in curr_neighbours.iter() {
            // For each neighbour, we check how many neighbours _it_ has. If it has 4 neighbours,
            // then it's an inner (non-border) node and not something we want right now.
            let neighbour_neighbours = self.get(neighbour).unwrap();
            if neighbour_neighbours.len() < 4 {
                // We also need to check in here that we aren't backtracking. If we don't have any
                // previous node, then we can go in either direction.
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

    /// Lays out the entire inner part of the grid (ie, everything that's not on the outer border).
    fn lay_out_inner(&self, layout: &mut [Vec<Option<i64>>]) {
        // We go from the outside in, one ring at a time. Once we hit the centre node, we know
        // we're done.
        for i in 1..=(layout.len() / 2) {
            // We start by getting a point in the "outside" direction of the current inner "corner"
            // that we're interested in, and using that to get the id of said corner node.
            let outside_p = Point2d::new(i, i - 1);
            let corner_id = self.get_inner_corner(layout, outside_p);

            // Then we use the new corner as a starting point to compute the rest of the ring. If
            // `lay_out_inner_ring()` returns `true`, then we're finished.
            if self.lay_out_inner_ring(layout, Point2d::new(i, i), corner_id) {
                break;
            }
        }
    }

    /// Gets the current "corner" id, given the coordinates of a point in the "outside" direction
    /// of said corner.
    fn get_inner_corner(&self, layout: &[Vec<Option<i64>>], outside_p: Point2d<usize>) -> i64 {
        let outside_v = layout[outside_p.y()][outside_p.x()].unwrap();
        let layout_neighbours_so_far = Self::get_layout_neighbours_so_far(layout, outside_p);
        let outside_neighbours = self.get(&outside_v).unwrap();

        // The outside neighbour will contain any nodes "beside" it and any nodes "outside" it, so
        // anything not already contained is the inner node we're looking for.
        for node in outside_neighbours {
            if !layout_neighbours_so_far.contains(node) {
                return *node;
            }
        }
        panic!("couldn't find inner corner");
    }

    /// This is the main layout function for inner nodes. It takes an initial point (the
    /// coordinates of the corner) as well as the id of the corner.
    fn lay_out_inner_ring(
        &self,
        layout: &mut [Vec<Option<i64>>],
        initial_p: Point2d<usize>,
        corner_id: i64,
    ) -> bool {
        let mut dir = Dir4::Right;
        let mut curr_p = initial_p.clone();
        let mut curr_v = corner_id;
        loop {
            layout[curr_p.y()][curr_p.x()] = Some(curr_v);

            // If we've reached the middle, our algorithm will start to fall apart. Luckily, we're
            // done, so just return.
            if curr_p.x() == layout[0].len() / 2 && curr_p.y() == layout.len() / 2 {
                return true;
            }

            // Find a node on the "outside" of the node we're now calling "prev".
            let (outside_prev_x, outside_prev_y) = dir
                .rotate_left_90()
                .apply_delta_to_usizes((curr_p.x(), curr_p.y()));
            let outside_prev = layout[outside_prev_y][outside_prev_x].unwrap();

            // Update the current point.
            let (next_x, next_y) = dir.apply_delta_to_usizes((curr_p.x(), curr_p.y()));
            curr_p = Point2d::new(next_x, next_y);

            // Like in `lay_out_border()`, this indicates that we've finished going the entire way
            // around the ring. We return false to let the caller know that we're just done the
            // current ring, not the entire grid.
            if curr_p == initial_p {
                return false;
            }

            // Find a node on the "outside" of the new current node.
            let (outside_curr_x, outside_curr_y) = dir
                .rotate_left_90()
                .apply_delta_to_usizes((curr_p.x(), curr_p.y()));
            let outside_curr = layout[outside_curr_y][outside_curr_x].unwrap();

            // Find the potential "next" node beside the current one. Note that we don't `unwrap()`
            // this one, because whether it's been filled in yet is important information - if it
            // has already been filled in, that tells us it might be in a ring outside of the
            // current one.
            let (next_of_curr_x, next_of_curr_y) =
                dir.apply_delta_to_usizes((curr_p.x(), curr_p.y()));
            let next_of_curr = layout[next_of_curr_y][next_of_curr_x];

            // And put that all together to find the next neighbour, and decide which direction to
            // keep going in.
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

    /// This bit doesn't look like much, but it does some heavy lifting. We need `curr` so we can
    /// get all the neighbours of the current node - that's our initial list of potential next
    /// nodes. `outside_prev` is a node in the "outside_prev" direction of the node before `curr`.
    /// We need it so that we can exclude it when we check `outside_curr`'s neighbours. Finally we
    /// have `next_of_curr`, which helps us determine which direction to go next (if it is `Some`,
    /// then it's part of a ring outside of the current one).
    fn next_inner_ring_neighbour(
        &self,
        curr: i64,
        outside_prev: i64,
        outside_curr: i64,
        next_of_curr: Option<i64>,
        dir: Dir4,
    ) -> (i64, Dir4) {
        let curr_neighbours = self.get(&curr).unwrap();
        let outside_next_neighbours = self.get(&outside_curr).unwrap();
        for neighbour in curr_neighbours.iter() {
            if *neighbour != outside_prev && outside_next_neighbours.contains(neighbour) {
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
