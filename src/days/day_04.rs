use char_enum_derive::CharEnum;

use std::io::{BufWriter, Write};

use aoclib_rs::{prep_io, printwriteln};

#[derive(Clone, Copy, Debug, Eq, PartialEq, CharEnum)]
enum Colour {
    #[char('?')]
    Unknown,

    #[char('r')]
    Red,

    #[char('o')]
    Orange,

    #[char('y')]
    Yellow,

    #[char('g')]
    Green,

    #[char('b')]
    Blue,

    #[char('v')]
    Violet,
}

#[derive(Debug, derive_more::Deref, derive_more::DerefMut)]
struct Barcode(Vec<Colour>);

impl Barcode {
    fn min_pat(&self) -> u64 {
        for len in 1..=self.len() {
            if let Ok(pat) = self.find_pat_of_len(len) {
                println!("{}: {:?} -> {:?}", pat.len(), self, pat);
                return pat.len() as u64;
            }
        }

        panic!("couldn't find a pattern");
    }

    fn find_pat_of_len(&self, len: usize) -> Result<Vec<Colour>, ()> {
        let mut pat = vec![Colour::Unknown; len];

        for (i, c) in self.iter().enumerate() {
            match pat[i % len] {
                Colour::Unknown => pat[i % len] = *c,
                tc if tc == *c || *c == Colour::Unknown => {}
                _ => return Err(()),
            }
        }

        Ok(pat)
    }
}

impl From<&str> for Barcode {
    fn from(v: &str) -> Self {
        Barcode(v.chars().map(Colour::from).collect())
    }
}

pub fn run(example: bool) {
    let mut contents = String::new();
    let (mut writer, contents) = prep_io(&mut contents, 4, example).unwrap();

    part1(&mut writer, &contents);
    part2(&mut writer, &contents);
}

fn part1<W: Write>(writer: &mut BufWriter<W>, contents: &Vec<&str>) {
    let barcodes: Vec<Barcode> = contents.iter().map(|s| Barcode::from(*s)).collect();

    let total: u64 = barcodes.iter().map(Barcode::min_pat).sum();
    printwriteln!(writer, "{}", total).unwrap();
}

fn part2<W: Write>(writer: &mut BufWriter<W>, contents: &Vec<&str>) {
    let barcode = Barcode::from(contents.join("").as_str());

    let len = barcode.min_pat();
    printwriteln!(writer, "{}", len).unwrap();
}
