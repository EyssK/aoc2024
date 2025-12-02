use std::{fs::File, io::Read, path::Path};

use anyhow::{anyhow, bail};

const TEST_TABLE: &str = "\
47|53
97|13
97|61
97|47
75|29
61|13
75|53
29|13
97|29
53|29
61|53
97|53
61|29
47|13
75|47
97|75
47|61
75|61
47|29
75|13
53|13

75,47,61,53,29
97,61,53,29,13
75,29,13
75,97,47,61,53
61,13,29
97,13,75,29,47\
";

fn parse_str(s: &str) -> (Rules, Updates) {
    let mut rules = Vec::new();
    let mut updates = Vec::new();
    for l in s.lines() {
        if let Ok(rule) = Rule::try_from(l) {
            rules.push(rule);
            continue;
        };
        if let Ok(update) = Update::try_from(l) {
            updates.push(update);
            continue;
        };
    }
    (Rules { r: rules }, Updates { u: updates })
}

fn parse_file(p: &Path) -> anyhow::Result<(Rules, Updates)> {
    let mut f = File::open(p)?;
    let mut buffer = String::new();
    f.read_to_string(&mut buffer)?;
    Ok(parse_str(&buffer))
}

type Page = u32;

#[derive(Debug)]
struct Update {
    p: Vec<Page>,
}

impl TryFrom<&str> for Update {
    type Error = anyhow::Error;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let u: Vec<&str> = value.split(',').collect();
        if u.len() < 2 {
            bail!("Cannot parse");
        }
        Ok(Update {
            p: u.iter()
                .filter_map(|s| u32::from_str_radix(s, 10).ok())
                .collect(),
        })
    }
}

impl Update {
    fn respect(&self, r: &Rule) -> bool {
        match (
            self.p.iter().position(|p| p == &r.l),
            self.p.iter().position(|p| p == &r.h),
        ) {
            (Some(index_l), Some(index_h)) => {
                if index_l < index_h {
                    true
                } else {
                    false
                }
            }
            _ => true,
        }
    }

    fn respect_all(&self, r: &Rules) -> bool {
        r.r.iter().all(|r| self.respect(r))
    }

    fn get_mid(&self) -> Page {
        self.p[self.p.len() / 2]
    }

    fn fix(&mut self, r: &Rule) {
        let index_l = self.p.iter().position(|p| p == &r.l).take().unwrap();
        let index_h = self.p.iter().position(|p| p == &r.h).take().unwrap();
        // println!(
        //     "DEBUG: swapping index {} and {}, value {} {} ",
        //     index_l, index_h, self.p[index_l], self.p[index_h]
        // );
        self.p.swap(index_l, index_h);
    }

    fn fix_all(&mut self, r: &Rules) {
        r.r.iter().for_each(|r| {
            if !self.respect(r) {
                self.fix(r);
            }
        });
    }
}

struct Rule {
    l: Page,
    h: Page,
}

impl TryFrom<&str> for Rule {
    type Error = anyhow::Error;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let mut s = value.split('|');
        match (s.next(), s.next()) {
            (Some(l), Some(h)) => Ok(Rule {
                l: u32::from_str_radix(l, 10)?,
                h: u32::from_str_radix(h, 10)?,
            }),
            _ => Err(anyhow!("Cannot parse")),
        }
    }
}

struct Rules {
    r: Vec<Rule>,
}

struct Updates {
    u: Vec<Update>,
}

impl Updates {
    fn part1(&self, r: &Rules) -> Vec<Page> {
        self.u
            .iter()
            .filter_map(|u| {
                if u.respect_all(&r) {
                    Some(u.get_mid())
                } else {
                    None
                }
            })
            .collect()
    }

    fn part2(&mut self, r: &Rules) -> Vec<Page> {
        self.u
            .iter_mut()
            .filter_map(|u| {
                if !u.respect_all(r) {
                    // fix until it pass all rules
                    loop {
                        // println!("DEBUG: before {:?}", u);
                        u.fix_all(r);
                        // println!("DEBUG: after {:?}", u);
                        if u.respect_all(r) {
                            break;
                        }
                    }
                    Some(u.get_mid())
                } else {
                    None
                }
            })
            .collect()
    }
}

mod test {
    use std::path::Path;

    use crate::day05::{parse_file, parse_str, TEST_TABLE};

    #[test]
    fn test_table_part1() {
        let (r, u) = parse_str(TEST_TABLE);
        let res = u.part1(&r);
        println!("{:?}", res);
        println!("{}", res.iter().sum::<u32>());
    }

    #[test]
    fn part1() {
        let (r, u) = parse_file(Path::new("./src/day05/input")).unwrap();
        let res = u.part1(&r);
        println!("{:?}", res);
        println!("{}", res.iter().sum::<u32>());
    }

    #[test]
    fn test_table_part2() {
        let (r, mut u) = parse_str(TEST_TABLE);
        let res = u.part2(&r);
        println!("{:?}", res);
        println!("{}", res.iter().sum::<u32>());
    }

    #[test]
    fn part2() {
        let (r, mut u) = parse_file(Path::new("./src/day05/input")).unwrap();
        let res = u.part2(&r);
        println!("{:?}", res);
        println!("{}", res.iter().sum::<u32>());
    }
}
