use std::{fs, sync::LazyLock};

use ahash::AHashMap;
use itertools::Itertools;

use crate::traits::Day;

pub struct Day2 {
    data: Vec<char>
}

static C_IDX: LazyLock<AHashMap<char, usize>> = LazyLock::new(|| {
    AHashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5),
    ])
});

impl Day2 {
    pub fn new() -> Self {
        let data = fs::read_to_string("data/year2026/day2")
        .expect("File not found")
        .chars().collect();
        Day2 { data }
    }
}


impl Day for Day2 {
    fn part_1(&mut self) -> u64 {
        let mut pos = 'r';
        let mut acc = 0;
        for c in self.data.iter() {
            let diff = C_IDX[c] as i32 - C_IDX[&pos] as i32;
            pos = *c;
            if diff == 0 {
                acc += 6;
            } else if diff < 0 {
                acc += 6 + diff;
            } else {
                acc += diff
            }
        }

        acc as u64
    }

    fn part_2(&mut self) -> u64 {
        let mut pos = 'r';
        let colors: Vec<char> = "roygbv".chars().collect();
        let mut counts = self.data.iter().counts();
        let l = self.data.len();
        let mut acc = 0;
        let mut i = 0; 
        while i < l {
            let mut y = C_IDX[&pos];
            // dbg!(i, y);
            while counts.get(&colors[y]).map_or(true, |&j| j == 0)  {
                if y == 0 {
                    y = 5;
                } else {
                    y -= 1;
                }
            }
            let diff = y as i32 - C_IDX[&pos] as i32;
            if diff == 0 {
                acc += 6;
            } else if diff < 0 {
                acc += 6 + diff;
            } else {
                acc += diff
            }
            pos = colors[y];
            if let Some(c) = counts.get_mut(&pos) {
                *c -= 1;
            }

            i+=1;
        }
        acc as u64
    }
}

