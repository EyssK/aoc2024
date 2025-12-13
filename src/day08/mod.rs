use std::{
    collections::{HashMap, HashSet},
    ops::{Add, Mul, Sub},
    process::exit,
};

use itertools::{self, Itertools};

const TEST: &str = "\
............
........0...
.....0......
.......0....
....0.......
......A.....
............
............
........A...
.........A..
............
............\
";

#[derive(Debug, PartialEq, Clone, PartialOrd, Eq, Ord, Hash)]
struct Antenna {
    x: i32,
    y: i32,
}

impl Antenna {
    fn is_in_range(&self, w: i32, h: i32) -> bool {
        self.x >= 0 && self.x < w && self.y >= 0 && self.y < w
    }
}

impl Add for &Antenna {
    type Output = Antenna;
    fn add(self, other: Self) -> Self::Output {
        Antenna {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl Sub for &Antenna {
    type Output = Antenna;
    fn sub(self, other: Self) -> Self::Output {
        Antenna {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

impl Mul<i32> for &Antenna {
    type Output = Antenna;
    fn mul(self, scalar: i32) -> Self::Output {
        Antenna {
            x: self.x * scalar,
            y: self.y * scalar,
        }
    }
}

type Resonnance = Antenna;

#[derive(Debug)]
struct Antennas {
    a: Vec<Antenna>,
}

impl Antennas {
    fn get_resonances(&self, w: i32, h: i32) -> HashSet<Resonnance> {
        let mut res = HashSet::new();
        self.a.iter().combinations(2).for_each(|mut v| {
            let a1 = v.pop().unwrap();
            let a2 = v.pop().unwrap();
            let r1 = a1 + &(&(a2 - a1) * 2);
            let r2 = a2 + &(&(a1 - a2) * 2);
            if r1.is_in_range(w, h) {
                res.insert(r1);
            }
            if r2.is_in_range(w, h) {
                res.insert(r2);
            }
        });
        res
    }

    fn get_resonances2(self, w: i32, h: i32) -> HashSet<Resonnance> {
        let mut res = HashSet::new();
        self.a.into_iter().combinations(2).for_each(|mut v| {
            let a1 = v.pop().unwrap();
            let a2 = v.pop().unwrap();
            res.insert(a1.clone());
            res.insert(a2.clone());
            let vec1 = &a1 - &a2;
            let vec2 = &a2 - &a1;
            let mut tmp_antenna1 = a1;
            let mut tmp_antenna2 = a2;
            loop {
                tmp_antenna1 = &tmp_antenna1 + &vec1;
                if tmp_antenna1.is_in_range(w, h) {
                    res.insert(tmp_antenna1.clone());
                } else {
                    break;
                }
            }
            loop {
                tmp_antenna2 = &tmp_antenna2 + &vec2;
                if tmp_antenna2.is_in_range(w, h) {
                    res.insert(tmp_antenna2.clone());
                } else {
                    break;
                }
            }
        });
        res
    }
}

fn parse_table(s: &str) -> HashMap<char, Antennas> {
    let mut l = s.lines();
    let mut antennas_list: HashMap<char, Antennas> = HashMap::new();
    let mut y = 0;
    l.for_each(|l| {
        let mut x = 0;
        l.chars().for_each(|c| {
            if c != '.' {
                match antennas_list.get_mut(&c) {
                    Some(a) => a.a.push(Antenna { x, y }),
                    None => {
                        antennas_list.insert(
                            c,
                            Antennas {
                                a: vec![Antenna { x, y }],
                            },
                        );
                    }
                }
            }
            x += 1;
        });
        y += 1;
    });
    antennas_list
}

fn part1(s: &str) {
    let mut l = s.lines();
    let width = l.next().unwrap().len() as i32;
    let height = (l.count() + 1) as i32;
    println!("Size\t{}\t{}", width, height);
    let antennas_list = parse_table(s);
    antennas_list
        .iter()
        .for_each(|(c, l)| println!("{}\t{:?}", c, l));

    let mut all_res: HashSet<Resonnance> = HashSet::new();
    antennas_list.iter().for_each(|(c, a)| {
        let r = a.get_resonances(width, height);
        // println!("res{c}\t{:?}", r);
        all_res.extend(r.into_iter());
    });
    let all_res: Vec<_> = all_res.iter().sorted().collect();
    println!("Part1\t{}", all_res.len());
}

fn part2(s: &str) {
    let mut l = s.lines();
    let width = l.next().unwrap().len() as i32;
    let height = (l.count() + 1) as i32;
    println!("Size\t{}\t{}", width, height);
    let antennas_list = parse_table(s);
    antennas_list
        .iter()
        .for_each(|(c, l)| println!("{}\t{:?}", c, l));

    let mut all_res: HashSet<Resonnance> = HashSet::new();
    antennas_list.into_iter().for_each(|(c, a)| {
        let r = a.get_resonances2(width, height);
        all_res.extend(r.into_iter());
    });
    println!("Part2\t{}", all_res.len());
}

mod test {
    use std::{fs::File, io::Read, path::Path};

    #[test]
    fn part1() {
        super::part1(super::TEST);
        let mut f = File::open(Path::new("./src/day08/input")).unwrap();
        let mut s = String::new();
        f.read_to_string(&mut s).unwrap();
        super::part1(&s);
    }

    #[test]
    fn part2() {
        super::part2(super::TEST);
        let mut f = File::open(Path::new("./src/day08/input")).unwrap();
        let mut s = String::new();
        f.read_to_string(&mut s).unwrap();
        super::part2(&s);
    }
}
