use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

fn parse(path: &Path) -> Vec<Vec<u32>> {
    let file = BufReader::new(File::open(path).unwrap());
    file.lines()
        .map(|l| {
            l.unwrap()
                .split_whitespace()
                .map(|s| s.parse().unwrap())
                .collect()
        })
        .collect()
}

enum ReportType {
    Increasing,
    Decreasing,
}

fn get_type(v: &Vec<u32>) -> Option<ReportType> {
    let mut sorted = v.clone();
    sorted.sort();
    if sorted == *v {
        return Some(ReportType::Increasing);
    } else {
        sorted.reverse();
        if sorted == *v {
            return Some(ReportType::Decreasing);
        } else {
            return None;
        }
    }
}

fn check_rules(v: Vec<u32>) -> bool {
    // println!("check_rules\t{:?}", v);
    match get_type(&v) {
        Some(ReportType::Increasing) => {
            // println!("v Increasing");
            let mut prev = v[0].clone();
            for i in &v[1..] {
                if (*i as i32 - prev as i32) > 3 {
                    // println!("return false");
                    return false;
                }
                if *i == prev {
                    return false;
                }
                prev = *i;
            }
        }
        Some(ReportType::Decreasing) => {
            // println!("v Decreasing");
            let mut prev = v[0].clone();
            for i in &v[1..] {
                if (prev as i32 - *i as i32) > 3 {
                    // println!("return false");
                    return false;
                }
                if *i == prev {
                    return false;
                }
                prev = *i;
            }
        }
        None => {
            // println!("v not dec nor inc");
            return false;
        }
    }
    // println!("return true");
    return true;
}

fn day02_part1() {
    let a = parse(&PathBuf::from("./src/day02/input.txt"));
    let res = a
        .iter()
        .filter(|v| check_rules(v.to_vec()))
        .collect::<Vec<_>>()
        .len();
    println!("Day02p1\t{res}",)
}

fn day02_part2() {
    let a = parse(&PathBuf::from("./src/day02/input.txt"));
    let res = a
        .into_iter()
        .filter(|v| {
            for dampened in 0..v.len() {
                let mut v = v.clone();
                v.remove(dampened);
                if check_rules(v.to_vec()) {
                    return true;
                }
            }
            return false;
        })
        .collect::<Vec<_>>()
        .len();
    println!("Day02p2\t{res}",)
}

mod test {

    #[test]
    fn test_day02_part1() {
        super::day02_part1();
    }
    #[test]
    fn test_day02_part2() {
        super::day02_part2();
    }
}
