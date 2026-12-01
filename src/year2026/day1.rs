use std::{cmp::Reverse, collections::BinaryHeap, fs};

use ahash::AHashMap;

use crate::traits::Day;

pub struct Day1 {
    data: Vec<i32>
}

impl Day1 {
    pub fn new() -> Self {
        let data = fs::read_to_string("data/year2026/day1")
        .expect("Data line could not be read")
        .lines()
        .enumerate()
        .map(|(n, line)| {
            let i = i32::from_str_radix(line, 10).expect(&format!("Line {} cannot be read", n+1));
            i
        })
        .collect()
        ;
        Day1 { data }
    }
}

#[derive(Debug, Eq, PartialEq, Ord, PartialOrd)]
struct Counts {
    count: i32,
    num: i32
}



impl Day for Day1 {
    fn part_1(&mut self) -> u64 {
        let mut counter: AHashMap<i32, i32> = AHashMap::new();
        self.data
            .iter().for_each(|l| {
                *counter.entry(*l).or_default() += 1;
            });
        
        
        let mut count_ord = BinaryHeap::new();
        counter
            .into_iter()
            .for_each(|(l, c)| {
                count_ord.push(Counts { count: c, num: l })
            });
        
        let mut ans = count_ord.pop().expect("Count is empty").num;
        ans *= count_ord.pop().expect("Count 1 is empty").num;
        ans *= count_ord.pop().expect("Count 2 is empty").num;

        ans as u64
    }

    fn part_2(&mut self) -> u64 {
                let mut counter: AHashMap<i32, i32> = AHashMap::new();
        self.data
            .iter().for_each(|l| {
                *counter.entry(*l).or_default() += 1;
            });
        
        
        let mut count_ord = BinaryHeap::new();
        counter
            .into_iter()
            .for_each(|(l, c)| {
                count_ord.push(Reverse(Counts { count: c, num: l }))
            });
        
        let mut ans = count_ord.pop().expect("Count is empty").0.num;
        ans *= count_ord.pop().expect("Count 1 is empty").0.num;
        ans *= count_ord.pop().expect("Count 2 is empty").0.num;

        ans as u64
    }
}