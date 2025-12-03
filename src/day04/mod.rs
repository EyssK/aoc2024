use anyhow::{self, bail};
use rayon;
use std::fs::File;
use std::io::Read;
use std::path::{Display, Path};

use rayon::prelude::*;

#[derive(Debug, Clone)]
pub struct Table {
    pub h: usize,
    pub w: usize,
    pub data: String,
}

const TEST_TABLE: &str = "\
MMMSXXMASM
MSAMXMSMSA
AMXSXMAAMM
MSAMASMSMX
XMASAMXAMM
XXAMMXXAMA
SMSMSASXSS
SAXAMASAAA
MAMMMXMMMM
MXMXAXMASX\
";

impl TryFrom<&Path> for Table {
    type Error = anyhow::Error;
    fn try_from(p: &Path) -> Result<Self, Self::Error> {
        let mut f = File::open(p)?;
        let mut s = String::new();
        f.read_to_string(&mut s)?;
        Ok(Self::from(s.as_str()))
    }
}

impl From<&str> for Table {
    fn from(value: &str) -> Self {
        let mut w = 0;
        let mut h = 0;
        let mut data = String::new();
        for line in value.split('\n') {
            w = line.len();
            data.push_str(line);
            h += 1;
        }
        Table { h, w, data }
    }
}

impl std::fmt::Display for Table {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut line = 0;
        writeln!(f, "{}\t{}", self.w, self.h)?;
        while let Some(l) = self.data.get(line..(line + self.w)) {
            writeln!(f, "{}", l)?;
            line += self.w;
        }
        Ok(())
    }
}

impl Table {
    pub fn get(&self, i: usize, j: usize) -> Option<char> {
        if !self.in_range(i, j) {
            return None;
        }
        self.data.chars().nth(i + j * self.w)
    }

    pub fn set(&mut self, l: char, i: usize, j: usize) -> anyhow::Result<()> {
        if !self.in_range(i, j) {
            bail!("set out of range");
        }

        let offset = i + j * self.w;
        self.data.replace_range(offset..offset + 1, &l.to_string());
        Ok(())
    }

    pub fn check_letter(&self, l: char, i: i32, j: i32) -> bool {
        if !self.in_range(i, j) {
            return false;
        }
        match self.get(i as usize, j as usize) {
            None => false,
            Some(l2) => l2 == l,
        }
    }

    pub fn search_letter(&self, l: char) -> Option<(usize, usize)> {
        if let Some(index) = self.data.chars().position(|c| c == l) {
            let i = index % self.w;
            let j = index / self.w;
            Some((i, j))
        } else {
            None
        }
    }

    pub fn in_range<T>(&self, i: T, j: T) -> bool
    where
        T: TryInto<usize>,
    {
        let i: usize = match i.try_into() {
            Ok(i) => i,
            Err(_) => return false,
        };
        let j: usize = match j.try_into() {
            Ok(j) => j,
            Err(_) => return false,
        };
        (i < self.w) && (j < self.h)
    }

    // count 'XMAS' words starting fron [i,j]
    fn count_words(&self, i: usize, j: usize) -> u32 {
        let i = i as i32;
        let j = j as i32;
        if !self.check_letter('X', i, j) {
            return 0;
        }
        let mut c = 0;
        // horizontal
        if self.check_letter('M', i + 1, j)
            && self.check_letter('A', i + 2, j)
            && self.check_letter('S', i + 3, j)
        {
            c += 1;
        }
        // horizontal reverse
        if self.check_letter('M', i - 1, j)
            && self.check_letter('A', i - 2, j)
            && self.check_letter('S', i - 3, j)
        {
            c += 1;
        }
        // vertical
        if self.check_letter('M', i, j + 1)
            && self.check_letter('A', i, j + 2)
            && self.check_letter('S', i, j + 3)
        {
            c += 1;
        }
        // vertical reverse
        if self.check_letter('M', i, j - 1)
            && self.check_letter('A', i, j - 2)
            && self.check_letter('S', i, j - 3)
        {
            c += 1;
        }
        // diagonal SW
        if self.check_letter('M', i + 1, j + 1)
            && self.check_letter('A', i + 2, j + 2)
            && self.check_letter('S', i + 3, j + 3)
        {
            c += 1;
        }
        // diagonal SE
        if self.check_letter('M', i - 1, j + 1)
            && self.check_letter('A', i - 2, j + 2)
            && self.check_letter('S', i - 3, j + 3)
        {
            c += 1;
        }
        // diagonal NW
        if self.check_letter('M', i + 1, j - 1)
            && self.check_letter('A', i + 2, j - 2)
            && self.check_letter('S', i + 3, j - 3)
        {
            c += 1;
        }
        // diagonal NE
        if self.check_letter('M', i - 1, j - 1)
            && self.check_letter('A', i - 2, j - 2)
            && self.check_letter('S', i - 3, j - 3)
        {
            c += 1;
        }
        c
    }

    fn check_cross(&self, i: usize, j: usize) -> bool {
        let i = i as i32;
        let j = j as i32;
        if !self.check_letter('A', i, j) {
            return false;
        }
        // 2 M on top
        if self.check_letter('M', i - 1, j - 1)
            && self.check_letter('M', i + 1, j - 1)
            && self.check_letter('S', i - 1, j + 1)
            && self.check_letter('S', i + 1, j + 1)
        {
            return true;
        }
        // 2 M on left
        if self.check_letter('M', i - 1, j - 1)
            && self.check_letter('M', i - 1, j + 1)
            && self.check_letter('S', i + 1, j - 1)
            && self.check_letter('S', i + 1, j + 1)
        {
            return true;
        }
        // 2 M on right
        if self.check_letter('M', i + 1, j - 1)
            && self.check_letter('M', i + 1, j + 1)
            && self.check_letter('S', i - 1, j - 1)
            && self.check_letter('S', i - 1, j + 1)
        {
            return true;
        }
        // 2 M on bottom
        if self.check_letter('M', i + 1, j + 1)
            && self.check_letter('M', i - 1, j + 1)
            && self.check_letter('S', i + 1, j - 1)
            && self.check_letter('S', i - 1, j - 1)
        {
            return true;
        }
        false
    }

    fn count_xmas(&self) -> u32 {
        let mut c = 0;
        for i in 0..self.w {
            for j in 0..self.h {
                c += self.count_words(i, j);
            }
        }
        c
    }

    fn par_count_xmas(&self) -> u32 {
        let res: Vec<u32> = (0..self.w)
            .into_par_iter()
            .map(|i| {
                let mut c = 0;
                for j in 0..self.h {
                    c += self.count_words(i, j);
                }
                c
            })
            .collect();
        res.iter().sum()
    }

    fn count_crosses(&self) -> u32 {
        let mut c = 0;
        for i in 0..self.w {
            for j in 0..self.h {
                if self.check_cross(i, j) {
                    c += 1;
                }
            }
        }
        c
    }

    fn par_count_crosses(&self) -> u32 {
        let res: Vec<u32> = (0..self.w)
            .into_par_iter()
            .map(|i| {
                let mut c = 0;
                for j in 0..self.h {
                    if self.check_cross(i, j) {
                        c += 1;
                    }
                }
                c
            })
            .collect();
        res.iter().sum()
    }
}

mod test {
    use std::{path::Path, time::Instant};

    use crate::day04::{Table, TEST_TABLE};

    #[test]
    fn test1() {
        let t = Table::from(TEST_TABLE);
        println!("{:?}\t{}\t{}", t, t.data.len(), TEST_TABLE.len());
    }

    #[test]
    fn test_get() {
        let t = Table::from(TEST_TABLE);
        println!("{}", t.get(1, 1).unwrap());
        assert!(t.get(10, 0).is_none());
        assert!(t.get(0, 10).is_none());
        assert!(t.get(0, 0).is_some());
        assert!(t.get(9, 1).is_some());
        assert!(t.get(9, 9).is_some());
    }

    #[test]
    fn part1() {
        let t = Table::from(TEST_TABLE);
        println!("{}", t.count_xmas());
        let t = Table::try_from(Path::new("./src/day04/input")).unwrap();
        println!("{}", t.data.len());

        let start = Instant::now();
        let res = t.count_xmas();
        let duration = start.elapsed();
        println!("Time elapsed in the count_xmas() is : {:?}", duration);
        println!("result is {res}");

        let start = Instant::now();
        let res = t.par_count_xmas();
        let duration = start.elapsed();
        println!("Time elapsed in the par_count_xmas() is : {:?}", duration);
        println!("result is {res}");
    }

    #[test]
    fn part2() {
        let t = Table::from(TEST_TABLE);
        println!("{}", t.count_crosses());
        let t = Table::try_from(Path::new("./src/day04/input")).unwrap();
        println!("{}", t.data.len());

        let start = Instant::now();
        let res = t.count_crosses();
        let duration = start.elapsed();
        println!("Time elapsed in the count_crosses() is : {:?}", duration);
        println!("result is {res}");

        let start = Instant::now();
        let res = t.par_count_crosses();
        let duration = start.elapsed();
        println!(
            "Time elapsed in the par_count_crosses() is : {:?}",
            duration
        );
        println!("result is {res}");
    }
}
