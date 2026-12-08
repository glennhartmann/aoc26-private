use std::{
    io::{BufWriter, Write},
    ops,
};

use aoclib_rs::{prep_io, printwriteln};

use substring::Substring;

#[derive(Debug)]
struct Password {
    seed: String,
    start: i64,
    len: i64,
}

impl Password {
    fn index(&self, index: i64) -> &str {
        if index < self.seed.len() as i64 {
            return self.seed.substring(index as usize, index as usize + 1);
        }
        let step = triangular_inverse(index - (self.seed.len() as i64)) + 1;
        let step_start_index = triangular(step - 1) + (self.seed.len() as i64);
        let index_offset = index - step_start_index;
        let rf = (step - 1) * 2 - index_offset;
        self.index(rf)
    }

    fn index_range(&self, r: ops::Range<i64>) -> String {
        let mut s = String::new();
        r.for_each(|i| s.push_str(&self.index(i)));
        s
    }

    fn get(&self, offset: i64) -> String {
        let idx = self.start - 1 + offset;
        self.index_range(idx..(idx + self.len))
    }
}

impl From<&Vec<&str>> for Password {
    fn from(v: &Vec<&str>) -> Self {
        if v.len() != 3 {
            panic!("invalid input");
        }

        Self {
            seed: v[0].split(": ").collect::<Vec<&str>>()[1].to_string(),
            start: v[1].split(": ").collect::<Vec<&str>>()[1].parse().unwrap(),
            len: v[2].split(": ").collect::<Vec<&str>>()[1].parse().unwrap(),
        }
    }
}

fn triangular(x: i64) -> i64 {
    x * (x + 1) / 2
}

fn triangular_inverse(y: i64) -> i64 {
    (-0.5f64 + (2f64 * (y as f64) + 0.25f64).sqrt()) as i64
}

pub fn run(example: bool) {
    let mut contents = String::new();
    let (mut writer, contents) = prep_io(&mut contents, 8, example).unwrap();

    let mut pw = Password::from(&contents);

    part1(&mut writer, &mut pw);
    part2(&mut writer, &mut pw);
}

fn part1<W: Write>(writer: &mut BufWriter<W>, pw: &mut Password) {
    let res = pw.get(0);
    printwriteln!(writer, "{}", res).unwrap();
}

fn part2<W: Write>(writer: &mut BufWriter<W>, pw: &mut Password) {
    const OFFSET: i64 = 100_000_000_000_000;

    let res = pw.get(OFFSET);
    printwriteln!(writer, "{}", res).unwrap();
}
