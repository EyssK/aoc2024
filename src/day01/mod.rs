use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

fn parse(path: &Path) -> (Vec<u32>, Vec<u32>) {
    let file = BufReader::new(fs::File::open(path).unwrap());
    file.lines()
        .fold((Vec::new(), Vec::new()), |(mut a, mut b), l| {
            let l = l.unwrap();
            let mut nbs = l.split_whitespace();
            a.push(u32::from_str_radix(nbs.next().expect("no a"), 10).expect("not a number"));
            b.push(u32::from_str_radix(nbs.next().expect("no b"), 10).expect("not a number"));
            (a, b)
        })
}

fn day01_part1() {
    let (mut a, mut b) = parse(&PathBuf::from("./src/day01/input.txt"));

    a.sort();
    b.sort();

    println!(
        "day01p1 result: {}",
        a.into_iter()
            .zip(b.into_iter())
            .map(|(a, b)| (b as i32 - a as i32).abs()) // be careful here
            .sum::<i32>()
    );
}

fn day01_part2() {
    let (a, b) = parse(&PathBuf::from("./src/day01/input.txt"));
    let res: u32 = a
        .iter()
        .map(|a| b.iter().filter(|b| *b == a).collect::<Vec<_>>().len() as u32 * a)
        .sum();
    println!("day01p2 result: {}", res);
}

fn solucep1() -> i32 {
    let f: File = std::fs::File::open("src/day01/input.txt").unwrap();
    let r: BufReader<File> = BufReader::new(f);

    let (mut firsts, mut seconds) = r
        .lines()
        .map(|line| {
            let vec = line
                .unwrap()
                .split_whitespace()
                .map(|s| s.parse::<u32>().unwrap())
                .collect::<Vec<u32>>();
            (
                vec.get(0).unwrap().to_owned(),
                vec.get(1).unwrap().to_owned(),
            )
        })
        .collect::<(Vec<u32>, Vec<u32>)>();

    firsts.sort_unstable();
    seconds.sort_unstable();

    let res: i32 = firsts
        .into_iter()
        .zip(seconds.into_iter())
        .map(|(first, second)| (second as i32 - first as i32).abs())
        .sum();
    res
}

mod test {

    #[test]
    fn test_day01_part1() {
        super::day01_part1();
    }
    #[test]
    fn test_day01_part2() {
        super::day01_part2();
    }
    #[test]
    fn test_solucep1() {
        println!("d1p1 solution {}", super::solucep1());
    }
}
