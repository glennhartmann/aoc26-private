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

    let mut trees = Vec::new();
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            if grid[y][x] == Cell::Tree {
                trees.push((x, y));
            }
        }
    }
    trees.sort_by(|a, b| a.0.cmp(&b.0));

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
        // This is the "top-left" corner of a potential square or set of squares.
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
            // This is the "top-right" corner of a potential square.
            if verify_square(
                grid,
                row as i32,
                col as i32,
                (x - col) as i32,
                (y as i32) - (row as i32),
            ) {
                squares += 1;
            }
        }
    }

    squares
}

fn verify_square(grid: &[Vec<Cell>], row: i32, col: i32, dx: i32, dy: i32) -> bool {
    let bottom_left = (col - dy, row + dx);
    let bottom_right = (bottom_left.0 + dx, bottom_left.1 + dy);

    let in_bounds_x = |x| x >= 0 && x < (grid[0].len() as i32);
    let in_bounds_y = |y| y >= 0 && y < (grid.len() as i32);

    if !in_bounds_x(bottom_left.0)
        || !in_bounds_y(bottom_left.1)
        || !in_bounds_x(bottom_right.0)
        || !in_bounds_y(bottom_right.1)
    {
        return false;
    }

    let bottom_left = (bottom_left.0 as usize, bottom_left.1 as usize);
    let bottom_right = (bottom_right.0 as usize, bottom_right.1 as usize);

    grid[bottom_left.1][bottom_left.0] == Cell::Tree
        && grid[bottom_right.1][bottom_right.0] == Cell::Tree
}

fn part2<W: Write>(writer: &mut BufWriter<W>, grid: &[Vec<Cell>], trees: &Vec<(usize, usize)>) {
    do_part(writer, grid, trees, true /* rotations_allowed */);
}
