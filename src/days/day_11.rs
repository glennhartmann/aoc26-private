use std::{
    io::{BufWriter, Write},
    sync::LazyLock,
};

use aoclib_rs::{prep_io, printwriteln};

use regex::Regex;

#[derive(Debug)]
struct Compy {
    acc: i64,
    program: Program,
}

impl Compy {
    fn new() -> Self {
        Self {
            acc: 0,
            program: Program::empty(),
        }
    }

    fn parse_program(&mut self, program: &Vec<&str>) {
        self.program = Program::from(program);
    }

    fn init(&mut self, acc: i64) {
        self.acc = acc;
    }

    fn exec(&mut self) {
        self.program.exec(&mut self.acc);
    }

    fn acc(&self) -> i64 {
        self.acc
    }
}

#[derive(Debug, derive_more::Deref, derive_more::DerefMut)]
struct Program(Vec<Instruction>);

impl Program {
    fn empty() -> Self {
        Self(Vec::new())
    }

    fn exec(&self, acc: &mut i64) {
        self.iter().for_each(|i| *acc = i.exec(*acc));
    }
}

impl From<&Vec<&str>> for Program {
    fn from(v: &Vec<&str>) -> Self {
        Self(v.iter().map(|i| Instruction::from(*i)).collect())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Instruction {
    Add(i64, Option<Cond>),
    Sub(i64, Option<Cond>),
}

impl Instruction {
    fn exec(&self, acc: i64) -> i64 {
        match self {
            Self::Add(x, c) => Self::maybe_add(*x, acc, acc, *c),
            Self::Sub(x, c) => Self::maybe_add(*x, -acc, acc, *c),
        }
    }

    fn maybe_add(x: i64, maybe_neg_acc: i64, acc: i64, c: Option<Cond>) -> i64 {
        if let Some(c) = c {
            if c.exec(acc) {
                x + maybe_neg_acc
            } else {
                acc
            }
        } else {
            x + maybe_neg_acc
        }
    }
}

impl From<&str> for Instruction {
    fn from(s: &str) -> Self {
        static RE: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^acc = ((acc \+ (-?[0-9]+))|((-?[0-9]+) - acc))( (.+))?$").unwrap()
        });

        let Some(caps) = RE.captures(s) else {
            panic!("invalid input");
        };

        let cond = caps.get(7).map(|m| m.as_str());
        let cond = if let Some(cond) = cond {
            Some(Cond::from(cond))
        } else {
            None
        };

        if let Some(add) = caps.get(3) {
            return Self::Add(add.as_str().parse().unwrap(), cond);
        }

        if let Some(sub) = caps.get(5) {
            return Self::Sub(sub.as_str().parse().unwrap(), cond);
        }

        panic!("invalid input");
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cond {
    Lt(i64),
    Gt(i64),
}

impl Cond {
    fn exec(&self, acc: i64) -> bool {
        match self {
            Self::Lt(i) => acc < *i,
            Self::Gt(i) => acc > *i,
        }
    }
}

impl From<&str> for Cond {
    fn from(s: &str) -> Self {
        static RE: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^if acc (<|>) (-?[0-9]+)$").unwrap());

        let Some(caps) = RE.captures(s) else {
            panic!("invalid input");
        };

        let i = caps[2].parse().unwrap();
        match &caps[1] {
            "<" => Self::Lt(i),
            ">" => Self::Gt(i),
            _ => panic!("invalid input"),
        }
    }
}

pub fn run(example: bool) {
    let mut contents = String::new();
    let (mut writer, contents) = prep_io(&mut contents, 11, example).unwrap();

    let mut compy = Compy::new();
    compy.parse_program(&contents);

    part1(&mut writer, &mut compy);
}

fn part1<W: Write>(writer: &mut BufWriter<W>, compy: &mut Compy) {
    compy.init(2026);
    compy.exec();
    let result = compy.acc();

    printwriteln!(writer, "{}", result).unwrap();
}
