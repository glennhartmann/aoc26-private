use std::{
    fmt,
    io::{BufWriter, Write},
};

use aoclib_rs::{dir::Dir4, prep_io, printwriteln};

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

    let board = Board::from(&contents);
    println!("{}", board);

    part1(&mut writer);
}

fn part1<W: Write>(writer: &mut BufWriter<W>) {
    printwriteln!(writer, "").unwrap();
}
