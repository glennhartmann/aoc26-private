use std::io::{BufWriter, Write};

use aoclib_rs::{prep_io, printwriteln};

use substring::Substring;

#[derive(Debug)]
struct Password {
    start: usize,
    len: usize,
    pw_buffer: String,
    pw: String,
}

impl Password {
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
    fn exec_step(&mut self, step: usize) {
        let substr = self
            .pw_buffer
            .substring(step - 1, (step - 1) * 2 + 1)
            .to_string();
        let new_part: String = substr.chars().rev().collect();
        self.pw_buffer.push_str(&new_part);
    }

    fn get(&self) -> &str {
        if self.pw == "" {
            panic!("password not generated yet");
        }
        &self.pw
    }
}

impl From<&Vec<&str>> for Password {
    fn from(v: &Vec<&str>) -> Self {
        if v.len() != 3 {
            panic!("invalid input");
        }

        let seed = v[0].split(": ").collect::<Vec<&str>>()[1];
        Self {
            start: v[1].split(": ").collect::<Vec<&str>>()[1].parse().unwrap(),
            len: v[2].split(": ").collect::<Vec<&str>>()[1].parse().unwrap(),
            pw_buffer: seed.to_string(),
            pw: String::new(),
        }
    }
}

pub fn run(example: bool) {
    let mut contents = String::new();
    let (mut writer, contents) = prep_io(&mut contents, 8, example).unwrap();

    let mut pw = Password::from(&contents);

    part1(&mut writer, &mut pw);
}

fn part1<W: Write>(writer: &mut BufWriter<W>, pw: &mut Password) {
    pw.gen_pw();
    let pw = pw.get();
    printwriteln!(writer, "{}", pw).unwrap();
}
