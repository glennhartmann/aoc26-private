use aoc26::{char_enum, char_enum_grid_extras, grid, grid_display};

use std::io::{BufWriter, Write};

use aoclib_rs::{point::Point2d, prep_io, printwriteln, vec};

char_enum!(Cell, (Empty, '.'), (Tree, '#'));

grid!(Grid, Cell);
char_enum_grid_extras!(Grid, Cell);

pub fn run(example: bool) {
    let mut contents = String::new();
    let (mut writer, contents) = prep_io(&mut contents, 3, example).unwrap();

    let grid = Grid::from(&contents);
    let mut trees = vec::build_sparse_2d_grid(&grid, |_, cell| *cell == Cell::Tree);
    trees.sort_by_key(|a| a.0.x());

    part1(&mut writer, &grid, &trees);
    part2(&mut writer, &grid, &trees);
}

fn part1<W: Write>(
    writer: &mut BufWriter<W>,
    grid: &[Vec<Cell>],
    trees: &[(Point2d<usize>, Cell)],
) {
    do_part(writer, grid, trees, false /* rotations_allowed */);
}

fn do_part<W: Write>(
    writer: &mut BufWriter<W>,
    grid: &[Vec<Cell>],
    trees: &[(Point2d<usize>, Cell)],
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
    trees: &[(Point2d<usize>, Cell)],
    i: usize,
    rotations_allowed: bool,
) -> i64 {
    let (p, _) = &trees[i];
    let (col, row) = (p.x(), p.y());

    let mut squares = 0;
    for tree in trees.iter().skip(i + 1) {
        let (p, _) = tree;
        let (x, y) = (p.x(), p.y());

        if ((rotations_allowed && y > row) || (!rotations_allowed && y == row))
            && verify_square(
                grid,
                row as i32,
                col as i32,
                (x - col) as i32,
                (y - row) as i32,
            )
        {
            squares += 1;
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

    grid[bottom_left.1 as usize][bottom_left.0 as usize] == Cell::Tree
        && grid[bottom_right.1 as usize][bottom_right.0 as usize] == Cell::Tree
}

fn part2<W: Write>(
    writer: &mut BufWriter<W>,
    grid: &[Vec<Cell>],
    trees: &[(Point2d<usize>, Cell)],
) {
    do_part(writer, grid, trees, true /* rotations_allowed */);
}
