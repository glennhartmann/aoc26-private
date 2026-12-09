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
        // The trivial case: if `index` is within the original seed, just return that character.
        if index < self.seed.len() as i64 {
            let idx = index as usize;
            return self.seed.substring(idx, idx + 1);
        }

        // Otherwise, notice that each step in the password generation algorithm adds one more
        // character than the previous step (starting with 1). In other words, you can calculate
        // the length of the password based on how many steps you've executed using the sum
        // `1 + 2 + ... + n` (plus the initial seed length). This is a well known sum
        // (<https://en.wikipedia.org/wiki/1_%2B_2_%2B_3_%2B_4_%2B_%E2%8B%AF>) so we can compute it
        // efficiently.
        //
        // However, what we really need first is the inverse. We're given an index and want to
        // compute the step it was added in. Luckily we can reverse the formula using the quadratic
        // formula and truncate the result to do just that.
        let seed_len = self.seed.len() as i64;
        let step = triangular_inverse(index - seed_len) + 1;

        // Then with the original (non-inverse) formula, we can easily determine the start index of
        // said step, and therefore the offset within the step where the original index lies.
        let step_start_index = triangular(step - 1) + seed_len;
        let index_offset = index - step_start_index;

        // Finally, we notice that at the beginning of each step, we need to refer back to index
        // `(step - 1) * 2`, and at each subsequent index within that step, we decrement the index
        // we need to refer back to (since the string is reversed). For example, here's what the
        // first few steps look like for a seed of length 5:
        //
        // Step 1:
        // pw[5] = pw[0]
        //
        // Step 2:
        // pw[6] = pw[2]
        // pw[7] = pw[1]
        //
        // Step 3:
        // pw[8]  = pw[4]
        // pw[9]  = pw[3]
        // pw[10] = pw[2]
        //
        // Step 4:
        // pw[11] = pw[6] = pw[2]
        // pw[12] = pw[5] = pw[0]
        // pw[13] = pw[4]
        // pw[14] = pw[3]
        //
        // Step 5:
        // pw[15] = pw[8] = pw[4]
        // pw[16] = pw[7] = pw[1]
        // pw[17] = pw[6] = pw[2]
        // pw[18] = pw[5] = pw[0]
        // pw[19] = pw[4]
        //
        // Step 6:
        // pw[20] = pw[10] = pw[2]
        // pw[21] = pw[9]  = pw[3]
        // pw[22] = pw[8]  = pw[4]
        // pw[23] = pw[7]  = pw[1]
        // pw[24] = pw[6]  = pw[2]
        // pw[25] = pw[5]  = pw[0]
        //
        // Step 7:
        // pw[26] = pw[12] = pw[5] = pw[0]
        // pw[27] = pw[11] = pw[6] = pw[2]
        // pw[28] = pw[10] = pw[2]
        // pw[29] = pw[9]  = pw[3]
        // pw[30] = pw[8]  = pw[4]
        // pw[31] = pw[7]  = pw[1]
        // pw[32] = pw[6]  = pw[2]
        //
        // Thus, we can recursively determine the value at each given index. Furthermore, since we
        // used the triangular inverse function (which is a square root), the index we need to
        // refer back to is roughly the square root of the index we were asked for, making it
        // efficient to find the value at indices even in the trillions.
        self.index((step - 1) * 2 - index_offset)
    }

    fn index_range(&self, r: ops::Range<i64>) -> String {
        let mut s = String::new();

        // not the most efficient, but we're working
        // with short strings.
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

/// Returns the `x`th Triangular Number (<https://en.wikipedia.org/wiki/Triangular_number>).
fn triangular(x: i64) -> i64 {
    x * (x + 1) / 2
}

/// The positive inverse of a Triangular Number. That is, if the `x`th triangular number is `y`,
/// then this function takes in `y` and returns the positive `x`. Valid for positive inputs.
/// Derived from the positive part of the quadratic formula for the equation in `triangular()`.
/// Truncates result to `i64`.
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
