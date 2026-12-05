use std::{
    collections::HashMap,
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

#[derive(Clone, Debug, derive_more::Deref, derive_more::DerefMut)]
struct Ops(Vec<Op>);

impl Ops {
    fn new() -> Self {
        Self(Vec::new())
    }

    // TODO: from
    fn from(s: &str) -> Self {
        Self(s.split_whitespace().map(Op::new).collect())
    }

    fn apply(&self, mut i: i64) -> i64 {
        self.iter().for_each(|op| i = op.apply(i));
        i
    }

    fn apply_0(&self) -> i64 {
        self.apply(0)
    }
}

pub fn run(example: bool) {
    let mut contents = String::new();
    let (mut writer, contents) = prep_io(&mut contents, 5, example).unwrap();

    let ops = Ops::from(contents[0]);

    part1(&mut writer, &ops);
}

fn part1<W: Write>(writer: &mut BufWriter<W>, ops: &Ops) {
    let mut triple_ops = Ops::new();
    triple_ops.append(&mut ops.clone());
    triple_ops.append(&mut ops.clone());
    triple_ops.append(&mut ops.clone());

    let mut v = Ops::new();
    let mut m = HashMap::new();
    n_choose_k(&triple_ops, &mut v, 1, &mut m);
    n_choose_k(&triple_ops, &mut v, 2, &mut m);
    n_choose_k(&triple_ops, &mut v, 3, &mut m);

    m.remove(&0);

    println!("0: (no buttons pushed)");

    let mut v: Vec<(i64, Ops)> = m.into_iter().collect();
    v.sort_by_key(|a| a.0.clone());

    let mut total = 0;
    v.iter().for_each(|(i, v)| {
        println!("{}: {:?}", i, v);
        total += i;
    });

    printwriteln!(writer, "{}", total).unwrap();
}

fn n_choose_k_rec(
    ops: &Ops,
    v: &mut Ops,
    start: usize,
    k: usize,
    max_k: usize,
    m: &mut HashMap<i64, Ops>,
) {
    if k == max_k {
        let i = v.apply_0();
        m.insert(i, v.clone());
        return;
    }

    for i in start..ops.len() {
        v.push(ops[i]);
        n_choose_k_rec(ops, v, i + 1, k + 1, max_k, m);
        v.pop();
    }
}

fn n_choose_k(ops: &Ops, v: &mut Ops, k: usize, m: &mut HashMap<i64, Ops>) {
    n_choose_k_rec(ops, v, 0, 0, k, m)
}
