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
    pw_buffer: String,
    pw: String,
    idx: i64,
}

impl Password {
    /*
    fn gen_pw(&mut self) {
        let req_len = self.start + self.len;
        let mut step = 1;
        while self.pw_buffer.len() < req_len {
            self.exec_step(step);
            step += 1;
        }
        self.pw = self
            .pw_buffer
            .substring(self.start - 1, self.start - 1 + self.len)
            .to_string();
    }

    // Rust can be so gross sometimes...
    fn exec_step(&mut self, step: i64) {
        let substr = self
            .pw_buffer
            .substring(step - 1, (step - 1) * 2 + 1)
            .to_string();
        let new_part: String = substr.chars().rev().collect();
        self.pw_buffer.push_str(&new_part);
    }
    */

    fn get(&self) -> &str {
        if self.pw == "" {
            panic!("password not generated yet");
        }
        &self.pw
    }

    fn start(&self) -> i64 {
        self.start
    }

    fn len(&self) -> i64 {
        self.len
    }

    fn index(&self, index: i64) -> String {
        println!("index[{}]", index);
        if index < self.seed.len() as i64 {
            let s = self
                .seed
                .substring(index as usize, index as usize + 1)
                .to_string();
            println!("= {}", s);
            return s;
        }
        let step = triangular_inverse(index - (self.seed.len() as i64)) + 1;
        println!("step: {}", step);
        let step_start_index = triangular(step - 1) + (self.seed.len() as i64);
        println!("step_start_index: {}", step_start_index);
        let index_offset = index - step_start_index;
        println!("index_offset: {}", index_offset);
        let rf = (step - 1) * 2 - index_offset;
        println!("ref: {}", rf);
        self.index(rf)
    }

    fn index_range(&self, r: ops::Range<i64>) -> String {
        let mut s = String::new();
        r.for_each(|i| s.push_str(&self.index(i)));
        s
    }
}

impl From<&Vec<&str>> for Password {
    fn from(v: &Vec<&str>) -> Self {
        if v.len() != 3 {
            panic!("invalid input");
        }

        let seed = v[0].split(": ").collect::<Vec<&str>>()[1];
        Self {
            seed: seed.to_string(),
            start: v[1].split(": ").collect::<Vec<&str>>()[1].parse().unwrap(),
            len: v[2].split(": ").collect::<Vec<&str>>()[1].parse().unwrap(),
            pw_buffer: seed.to_string(),
            pw: String::new(),
            idx: 0,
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
    //part2(&mut writer, &mut pw);
}

fn part1<W: Write>(writer: &mut BufWriter<W>, pw: &mut Password) {
    /*
    pw.gen_pw();
    let pw = pw.get();
    printwriteln!(writer, "{}", pw).unwrap();
    */
    let res = pw.index_range((pw.start() - 1)..(pw.start() - 1 + pw.len()));
    printwriteln!(writer, "{}", res).unwrap();
}

fn part2<W: Write>(writer: &mut BufWriter<W>, pw: &mut Password) {
    const OFFSET: i64 = 100_000_000_000_000;

    let res = pw.index(OFFSET + pw.start());
    printwriteln!(writer, "{}", res).unwrap();
}
