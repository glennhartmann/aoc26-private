use std::io::{BufWriter, Write};

use aoclib_rs::{prep_io, printwriteln};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Cell {
    Empty,
    Tree,
}

impl From<char> for Cell {
    fn from(c: char) -> Self {
        match c {
            '.' => Cell::Empty,
            '#' => Cell::Tree,
            _ => panic!("invalid input: {}", c),
        }
    }
}

pub fn run(example: bool) {
    let mut contents = String::new();
    let (mut writer, contents) = prep_io(&mut contents, 3, example).unwrap();

    let grid: Vec<Vec<Cell>> = contents
        .iter()
        .map(|row| row.chars().map(Cell::from).collect())
        .collect();

    // From the grid, get a flat `Vec` of (x, y) coordinates of the trees. Is this easier or more
    // clear than nested for loops? PROBABLY NOT!
    let mut trees: Vec<(usize, usize)> = grid
        .iter()
        .enumerate()
        .map(|(y, row)| {
            row.iter()
                .enumerate()
                .map(move |(x, e)| (x, y, e))
                .filter(|e| *e.2 == Cell::Tree)
                .map(|e| (e.0, e.1))
        })
        .flatten()
        .collect();
    trees.sort_by(|a, b| b.0.cmp(&a.0));

    part1(&mut writer, &grid, &trees);
    part2(&mut writer, &grid, &trees);
}

fn part1<W: Write>(writer: &mut BufWriter<W>, grid: &[Vec<Cell>], trees: &Vec<(usize, usize)>) {
    do_part(writer, grid, trees, false /* rotations_allowed */);
}

fn do_part<W: Write>(
    writer: &mut BufWriter<W>,
    grid: &[Vec<Cell>],
    trees: &Vec<(usize, usize)>,
    rotations_allowed: bool,
) {
    let mut squares = 0;
    for i in 0..trees.len() {
        // This is the top-left corner of a potential square or set of squares.
        squares += find_squares(grid, trees, i, rotations_allowed);
    }
    printwriteln!(writer, "{}", squares).unwrap();
}

fn find_squares(
    grid: &[Vec<Cell>],
    trees: &Vec<(usize, usize)>,
    i: usize,
    rotations_allowed: bool,
) -> i64 {
    let (col, row) = trees[i];

    let mut squares = 0;
    for j in (i + 1)..trees.len() {
        let (x, y) = trees[j];

        if rotations_allowed || y == row {
            // This is the top-right corner of a potential square.
            if verify_square(grid, row, col, x - col, y - row) {
                squares += 1;
            }
        }
    }

    squares
}

fn verify_square(grid: &[Vec<Cell>], row: usize, col: usize, dx: usize, dy: usize) -> bool {
    row + side_len < grid.len()
        && grid[row + side_len][col] == Cell::Tree
        && grid[row + side_len][col + side_len] == Cell::Tree
}

fn part2<W: Write>(writer: &mut BufWriter<W>, grid: &[Vec<Cell>], trees: &Vec<(usize, usize)>) {
    do_part(writer, grid, trees, true /* rotations_allowed */);
}
