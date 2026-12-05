use std::{
    io::{BufWriter, Write},
    sync::LazyLock,
};

use aoclib_rs::{prep_io, printwriteln};

use regex::Regex;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Op {
    Append(i64),
    Mult(i64),
    Div(i64),
    Replace(i64, i64),
    Oct,
    Backspace,
}

impl Op {
    fn new(s: &str) -> Self {
        static APPEND_RE: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^\[([0-9]+)\]$").unwrap());
        static MULT_RE: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^\[\*([0-9]+)\]$").unwrap());
        static DIV_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[/([0-9]+)\]$").unwrap());
        static REPLACE_RE: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^\[([0-9]+)->([0-9]+)\]$").unwrap());

        if s == "[oct]" {
            Self::Oct
        } else if s == "[bksp]" {
            Self::Backspace
        } else if let Some(caps) = APPEND_RE.captures(s) {
            Self::Append((&caps[1]).parse().unwrap())
        } else if let Some(caps) = MULT_RE.captures(s) {
            Self::Mult((&caps[1]).parse().unwrap())
        } else if let Some(caps) = DIV_RE.captures(s) {
            Self::Div((&caps[1]).parse().unwrap())
        } else if let Some(caps) = REPLACE_RE.captures(s) {
            Self::Replace((&caps[1]).parse().unwrap(), (&caps[2]).parse().unwrap())
        } else {
            panic!("bad input");
        }
    }

    fn apply(&self, i: i64) -> i64 {
        match self {
            Self::Append(op) => i * 10 + op,
            Self::Mult(op) => i * op,
            Self::Div(op) => i / op,
            Self::Replace(old, new) => i
                .to_string()
                .replace(&old.to_string(), &new.to_string())
                .parse()
                .unwrap(),
            Self::Oct => format!("{:o}", i).parse().unwrap(),
            Self::Backspace => i / 10,
        }
    }
}

#[derive(Debug, derive_more::Deref, derive_more::DerefMut)]
struct Ops(Vec<Op>);

impl Ops {
    fn new(s: &str) -> Self {
        Self(s.split_whitespace().map(Op::new).collect())
    }
}

pub fn run(example: bool) {
    let mut contents = String::new();
    let (mut writer, contents) = prep_io(&mut contents, 5, example).unwrap();

    let ops = Ops::new(contents[0]);

    part1(&mut writer, &ops);
}

fn part1<W: Write>(writer: &mut BufWriter<W>, ops: &Ops) {
    printwriteln!(writer, "").unwrap();
}
