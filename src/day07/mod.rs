use anyhow::Result;

#[derive(Debug, Clone)]
struct Equation {
    res: u64,
    digits: Vec<u32>,
}

#[derive(Debug, Clone)]
struct Equations {
    eqs: Vec<Equation>,
}

impl From<&str> for Equations {
    fn from(value: &str) -> Self {
        Equations {
            eqs: value.lines().map(|l| l.into()).collect(),
        }
    }
}

impl From<&str> for Equation {
    fn from(value: &str) -> Self {
        let (res, eq) = value.split_once(':').unwrap();
        let digits = eq.split(' ').filter_map(|d| d.parse().ok()).rev().collect();
        let res = match res.parse::<u64>() {
            Ok(n) => n,
            Err(e) => panic!("Cannot parse {res}: ({e})"),
        };
        Equation { res, digits }
    }
}

fn step(res: u64, p: &Part, acc: u64, mut v: Vec<u32>) -> Option<u64> {
    // println!("Step\t{res}\t{acc}\t{:?}", v);
    let f = match v.pop() {
        Some(f) => f as u64,
        None => {
            if res == acc {
                // println!("End\t{res}\t{acc}\tSolvable");
                return Some(res);
            } else {
                // println!("End\t{res}\t{acc}\tNotSolvable");
                return None;
            };
        }
    };
    let mult = (if acc == 0 { 1 } else { acc }) * f;
    let add = acc + f;
    if let Some(res_mult) = if (mult <= res) {
        step(res, p, mult, v.clone())
    } else {
        None
    } {
        return Some(res_mult);
    };

    if let Some(res_add) = if (add <= res) {
        step(res, p, add, v.clone())
    } else {
        None
    } {
        return Some(res_add);
    };

    if *p == Part::Part1 {
        return None;
    }

    let concat: u64 = format!("{}{}", acc.to_string(), f.to_string())
        .parse()
        .unwrap();
    if let Some(res_concat) = if (concat <= res) {
        step(res, p, concat, v)
    } else {
        None
    } {
        return Some(res_concat);
    };
    None
}

#[derive(PartialEq)]
enum Part {
    Part1,
    Part2,
}

impl Equation {
    fn solvable(self, p: &Part) -> Option<u64> {
        step(self.res, p, 0, self.digits)
    }
}

impl Equations {
    fn solve_all(self, p: &Part) -> Vec<Option<u64>> {
        self.eqs
            .into_iter()
            .map(|eq| {
                let res = eq.clone().solvable(p);
                // println!("{:?}\t{:?}", eq, res);
                res
            })
            .collect()
    }

    fn part1(self) {
        let c: Vec<_> = self
            .solve_all(&Part::Part1)
            .into_iter()
            .filter(|s| s.is_some())
            .collect();
        let res: u64 = c.iter().filter(|r| r.is_some()).map(|r| r.unwrap()).sum();
        println!("part1\t{}\t{res}", c.len(),);
    }

    fn part2(self) {
        let c: Vec<_> = self
            .solve_all(&Part::Part2)
            .into_iter()
            .filter(|s| s.is_some())
            .collect();
        let res: u64 = c.iter().filter(|r| r.is_some()).map(|r| r.unwrap()).sum();
        println!("part1\t{}\t{res}", c.len(),);
    }
}

const TEST_TABLE: &str = "\
190: 10 19
3267: 81 40 27
83: 17 5
156: 15 6
7290: 6 8 6 15
161011: 16 10 13
192: 17 8 14
21037: 9 7 18 13
292: 11 6 16 20\
";

mod test {
    use std::{fs::File, io::Read, path::Path, time::Instant};

    use crate::day07::Part;

    use super::{Equations, TEST_TABLE};

    #[test]
    fn test_parse_test() {
        let e: Equations = TEST_TABLE.into();
        e.clone().part1();
        e.clone().part2();
    }

    #[test]
    fn test_parse_real() {
        let mut f = File::open(Path::new("./src/day07/input")).unwrap();
        let mut s = String::new();
        f.read_to_string(&mut s).unwrap();
        let e: Equations = s.as_str().into();
        e.clone().part1();
        e.clone().part2();
    }
}
