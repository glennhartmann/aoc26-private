use std::{
    fmt,
    io::{BufWriter, Write},
};

use aoclib_rs::{prep_io, printwriteln};

#[derive(Clone, Debug, PartialEq)]
enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl From<char> for Tile {
    fn from(c: char) -> Self {
        match c {
            '.' => Self::Path,
            '#' => Self::Crystal,
            '@' => Self::Robot,
            'S' => Self::Shelter,
            _ => panic!("invalid input"),
        }
    }
}

#[derive(Debug, derive_more::Deref, derive_more::DerefMut)]
struct Region(Vec<Vec<Tile>>);

impl From<&[&str]> for Region {
    fn from(v: &[&str]) -> Self {
        Self(
            v.iter()
                .map(|row| row.chars().map(Tile::from).collect())
                .collect(),
        )
    }
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Tile::Path => write!(f, ".")?,
            Tile::Crystal => write!(f, "#")?,
            Tile::Robot => write!(f, "@")?,
            Tile::Shelter => write!(f, "S")?,
        }
        Ok(())
    }
}

impl fmt::Display for Region {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.iter() {
            for tile in row {
                write!(f, "{}", tile)?;
            }
            write!(f, "\n")?;
        }
        Ok(())
    }
}

#[derive(Debug, derive_more::Deref, derive_more::DerefMut)]
struct Regions(Vec<Region>);

impl From<&Vec<&str>> for Regions {
    fn from(v: &Vec<&str>) -> Self {
        let mut r = Self(Vec::new());

        let mut it = v.iter();
        let mut prev_pos = 0;
        loop {
            let pos = it.position(|row| row.is_empty());
            let Some(pos) = pos else {
                r.push(Region::from(&v[prev_pos..]));
                break;
            };
            r.push(Region::from(&v[prev_pos..(prev_pos + pos)]));
            prev_pos = prev_pos + pos + 1;
        }

        r
    }
}

impl fmt::Display for Regions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (r, region) in self.iter().enumerate() {
            write!(f, "{}", region)?;
            if r < self.len() - 1 {
                write!(f, "\n")?;
            }
        }
        Ok(())
    }
}

pub fn run(example: bool) {
    let mut contents = String::new();
    let (mut writer, contents) = prep_io(&mut contents, 10, example).unwrap();

    let r = Regions::from(&contents);
    println!("{}", r);

    part1(&mut writer);
}

fn part1<W: Write>(writer: &mut BufWriter<W>) {
    printwriteln!(writer, "").unwrap();
}
