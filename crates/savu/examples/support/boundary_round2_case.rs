//! Prospective round-2 fixture dimensions and named-buffer predictions.
#![allow(dead_code)]

pub const T: usize = 8192;
pub const M: usize = 16;
pub const SIZES: [usize; 2] = [262_144, 4_194_304];
pub const CASES: [&str; 5] = ["t1", "t2-all", "t2-sparse", "t3", "t4"];
pub const RESIDUAL_MAX: i64 = 857_782;
pub const PRE_RUN_ERROR: usize = 196_608;
pub const PADDING: usize = 1 << 20;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Case {
    pub name: &'static str,
    pub n: usize,
    pub m: usize,
    pub t: usize,
}

impl Case {
    pub fn parse(name: &str, n: usize, tiny: bool) -> Option<Self> {
        let name = CASES.into_iter().find(|&s| s == name)?;
        if (tiny && n != 16) || (!tiny && !SIZES.contains(&n)) {
            return None;
        }
        Some(Self {
            name,
            n,
            m: M,
            t: if tiny { 8 } else { T },
        })
    }

    pub fn count(self) -> bool {
        matches!(self.name, "t1" | "t2-all" | "t2-sparse")
    }

    pub fn input_bytes(self) -> usize {
        8 * self.n * self.m
    }

    pub fn backing_per_batch(self) -> usize {
        if self.name == "t4" {
            self.input_bytes()
        } else {
            8 * self.n
        }
    }

    pub fn survivors(self) -> usize {
        let rows = self.n * self.m;
        if self.name == "t2-sparse" {
            rows.div_ceil(1024)
        } else {
            rows
        }
    }

    pub fn count_updates(self) -> usize {
        if !self.count() {
            0
        } else if self.name == "t2-sparse" {
            self.survivors().div_ceil(self.t)
        } else {
            self.m
        }
    }

    pub fn named_query(self) -> usize {
        let mask = self.n.div_ceil(64) * 8;
        match self.name {
            "t1" | "t2-all" => 8 * self.n,
            "t2-sparse" => (8 * self.n).div_ceil(64) * 64 + mask + 8,
            "t3" | "t4" => mask + 8,
            _ => unreachable!(),
        }
    }

    pub fn expected_undecided(self) -> bool {
        self.named_query() <= 2 * PRE_RUN_ERROR
    }

    pub fn held_bytes(self) -> usize {
        if self.count() { 8 } else { self.input_bytes() }
    }

    pub fn held_input_buffers(self) -> usize {
        match self.name {
            "t3" => self.m,
            "t4" => 1,
            _ => 0,
        }
    }
}
