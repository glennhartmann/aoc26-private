use std::{
    collections::HashSet,
    fmt,
    hash::Hash,
    io::{BufWriter, Write},
};

use aoclib_rs::{prep_io, printwriteln};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Tile {
    Obstruction,
    DamagedTrace,
    VerticalTrace,
    HorizontalTrace,
    DownLeftTrace,
    DownRightTrace,
    UpLeftTrace,
    UpRightTrace,
}

impl From<char> for Tile {
    fn from(c: char) -> Self {
        match c {
            '#' => Self::Obstruction,
            '.' => Self::DamagedTrace,
            '|' => Self::VerticalTrace,
            '-' => Self::HorizontalTrace,
            '7' => Self::DownLeftTrace,
            'F' => Self::DownRightTrace,
            'J' => Self::UpLeftTrace,
            'L' => Self::UpRightTrace,
            _ => panic!("invalid tile"),
        }
    }
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let c = match self {
            Self::Obstruction => '#',
            Self::DamagedTrace => '.',
            Self::VerticalTrace => '|',
            Self::HorizontalTrace => '-',
            Self::DownLeftTrace => '7',
            Self::DownRightTrace => 'F',
            Self::UpLeftTrace => 'J',
            Self::UpRightTrace => 'L',
        };
        write!(f, "{}", c)
    }
}

#[derive(derive_more::Deref, derive_more::DerefMut)]
struct Board(Vec<Vec<Tile>>);

impl Board {
    fn solve(&mut self) {
        for y in 0..self.len() {
            for x in 0..self[0].len() {
                self.solve_tile(x, y);
            }
        }
    }

    fn solve_tile(&mut self, x: usize, y: usize) {
        if self[y][x] != Tile::DamagedTrace {
            return;
        }

        let mut possibilities = HashSet::from([
            Tile::VerticalTrace,
            Tile::HorizontalTrace,
            Tile::DownLeftTrace,
            Tile::DownRightTrace,
            Tile::UpLeftTrace,
            Tile::UpRightTrace,
        ]);

        self.remove_impossible(x, y, &mut possibilities);
        self.apply_constraints(x, y, &mut possibilities);
        self.modify_and_recurse(x, y, &mut possibilities);
    }

    fn remove_impossible(&self, x: usize, y: usize, possibilities: &mut HashSet<Tile>) {
        if let Some(up) = self.safe_get(x, y, 0, -1) {
            match up {
                Tile::Obstruction
                | Tile::HorizontalTrace
                | Tile::UpRightTrace
                | Tile::UpLeftTrace => {
                    Self::remove_up(possibilities);
                }
                _ => {}
            }
        } else {
            Self::remove_up(possibilities);
        }

        if let Some(down) = self.safe_get(x, y, 0, 1) {
            match down {
                Tile::Obstruction
                | Tile::HorizontalTrace
                | Tile::DownRightTrace
                | Tile::DownLeftTrace => {
                    Self::remove_down(possibilities);
                }
                _ => {}
            }
        } else {
            Self::remove_down(possibilities);
        }

        if let Some(left) = self.safe_get(x, y, -1, 0) {
            match left {
                Tile::Obstruction
                | Tile::VerticalTrace
                | Tile::UpLeftTrace
                | Tile::DownLeftTrace => {
                    Self::remove_left(possibilities);
                }
                _ => {}
            }
        } else {
            Self::remove_left(possibilities);
        }

        if let Some(right) = self.safe_get(x, y, 1, 0) {
            match right {
                Tile::Obstruction
                | Tile::VerticalTrace
                | Tile::UpRightTrace
                | Tile::DownRightTrace => {
                    Self::remove_right(possibilities);
                }
                _ => {}
            }
        } else {
            Self::remove_right(possibilities);
        }
    }

    fn apply_constraints(&self, x: usize, y: usize, possibilities: &mut HashSet<Tile>) {
        // TODO: need to encode constraints as well. eg:
        // ..........
        // .|.F..|...
        // ..|....-..
        // ...L.F-..J
        // L...#...-.
        // .....-...|
        // ..7#L..|..
        // |.........
        // ..||..-.-.
        // ..........
        //
        // =>
        //
        // F7F-.....7
        // |||F..|L..
        // ..||FJL-..
        // ...LJF-..J
        // L..7#L..-7
        // F..JF-.F7|
        // |F7#L..|||
        // |||F...JLJ
        // ||||..---7
        // LJLJL----J
        //
        // You know the 2nd one must be 7 because it has to connect to left and down.
        //
        // Use set intersection.

        if let Some(up) = self.safe_get(x, y, 0, -1) {
            match up {
                Tile::DownRightTrace | Tile::DownLeftTrace | Tile::VerticalTrace => {
                    *possibilities = possibilities
                        .intersection(&HashSet::from([
                            Tile::UpRightTrace,
                            Tile::UpLeftTrace,
                            Tile::VerticalTrace,
                        ]))
                        .copied()
                        .collect();
                }
                _ => {}
            }
        }

        if let Some(down) = self.safe_get(x, y, 0, 1) {
            match down {
                Tile::UpRightTrace | Tile::UpLeftTrace | Tile::VerticalTrace => {
                    *possibilities = possibilities
                        .intersection(&HashSet::from([
                            Tile::DownRightTrace,
                            Tile::DownLeftTrace,
                            Tile::VerticalTrace,
                        ]))
                        .copied()
                        .collect();
                }
                _ => {}
            }
        }
        if let Some(left) = self.safe_get(x, y, -1, 0) {
            match left {
                Tile::UpRightTrace | Tile::DownRightTrace | Tile::HorizontalTrace => {
                    *possibilities = possibilities
                        .intersection(&HashSet::from([
                            Tile::UpLeftTrace,
                            Tile::DownLeftTrace,
                            Tile::HorizontalTrace,
                        ]))
                        .copied()
                        .collect();
                }
                _ => {}
            }
        }

        if let Some(right) = self.safe_get(x, y, 1, 0) {
            match right {
                Tile::UpLeftTrace | Tile::DownLeftTrace | Tile::HorizontalTrace => {
                    *possibilities = possibilities
                        .intersection(&HashSet::from([
                            Tile::UpRightTrace,
                            Tile::DownRightTrace,
                            Tile::HorizontalTrace,
                        ]))
                        .copied()
                        .collect();
                }
                _ => {}
            }
        }
    }

    fn modify_and_recurse(&mut self, x: usize, y: usize, possibilities: &HashSet<Tile>) {
        if possibilities.len() == 1 {
            possibilities.iter().for_each(|p| {
                self[y][x] = *p;
            });

            if let Some(coords) = self.safe_to_get(x, y, 0, 1) {
                self.solve_tile(coords.0, coords.1);
            }

            if let Some(coords) = self.safe_to_get(x, y, 0, -1) {
                self.solve_tile(coords.0, coords.1);
            }

            if let Some(coords) = self.safe_to_get(x, y, 1, 0) {
                self.solve_tile(coords.0, coords.1);
            }

            if let Some(coords) = self.safe_to_get(x, y, -1, 0) {
                self.solve_tile(coords.0, coords.1);
            }
        }
    }

    fn remove_up(p: &mut HashSet<Tile>) {
        p.remove(&Tile::VerticalTrace);
        p.remove(&Tile::UpLeftTrace);
        p.remove(&Tile::UpRightTrace);
    }

    fn remove_down(p: &mut HashSet<Tile>) {
        p.remove(&Tile::VerticalTrace);
        p.remove(&Tile::DownLeftTrace);
        p.remove(&Tile::DownRightTrace);
    }

    fn remove_left(p: &mut HashSet<Tile>) {
        p.remove(&Tile::HorizontalTrace);
        p.remove(&Tile::DownLeftTrace);
        p.remove(&Tile::UpLeftTrace);
    }

    fn remove_right(p: &mut HashSet<Tile>) {
        p.remove(&Tile::HorizontalTrace);
        p.remove(&Tile::DownRightTrace);
        p.remove(&Tile::UpRightTrace);
    }

    fn safe_get(&self, x: usize, y: usize, dx: i32, dy: i32) -> Option<Tile> {
        if let Some(coords) = self.safe_to_get(x, y, dx, dy) {
            Some(self[coords.1][coords.0])
        } else {
            None
        }
    }

    fn safe_to_get(&self, x: usize, y: usize, dx: i32, dy: i32) -> Option<(usize, usize)> {
        if dx < -1 || dx > 1 || dy < -1 || dy > 1 {
            panic!("invalid dx and/or dy");
        }

        if (x == 0 && dx == -1)
            || (y == 0 && dy == -1)
            || (x == self[0].len() - 1 && dx == 1)
            || (y == self.len() - 1 && dy == 1)
        {
            return None;
        }

        Some((((x as i32) + dx) as usize, ((y as i32) + dy) as usize))
    }

    fn print_time(&self) -> i64 {
        let mut total = 0;

        self.iter().enumerate().for_each(|(y, row)| {
            row.iter().enumerate().for_each(|(x, tile)| {
                total += (1 + (y as i64) + 1000 * (x as i64))
                    * match tile {
                        Tile::VerticalTrace => 2,
                        Tile::HorizontalTrace => 3,
                        Tile::DownLeftTrace => 7,
                        Tile::DownRightTrace => 5,
                        Tile::UpLeftTrace => 13,
                        Tile::UpRightTrace => 11,
                        _ => 0,
                    };
            })
        });

        total
    }
}

impl From<&Vec<&str>> for Board {
    fn from(v: &Vec<&str>) -> Self {
        Self(
            v.iter()
                .map(|row| row.chars().map(Tile::from).collect())
                .collect(),
        )
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.iter() {
            for tile in row.iter() {
                write!(f, "{}", tile)?;
            }
            write!(f, "\n")?;
        }
        Ok(())
    }
}

pub fn run(example: bool) {
    let mut contents = String::new();
    let (mut writer, contents) = prep_io(&mut contents, 9, example).unwrap();

    let mut board = Board::from(&contents);

    part1(&mut writer, &mut board);
}

fn part1<W: Write>(writer: &mut BufWriter<W>, board: &mut Board) {
    board.solve();
    println!("{}", board);
    let t = board.print_time();
    printwriteln!(writer, "{}", t).unwrap();
}
