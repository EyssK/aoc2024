use std::fs::read_to_string;

use anyhow::{anyhow, Context, Result};

#[derive(Debug)]
enum Operation {
    Mul(Mul),
    Do,
    Dont,
}

#[derive(Debug)]
struct Mul {
    a: u32,
    b: u32,
}

impl Mul {
    fn res(&self) -> u32 {
        self.a * self.b
    }
}

fn parser(s: &str) -> Result<Operation> {
    if s[0..4] == *"mul(" {
        match s[4..].split_once(',') {
            Some((n, rest)) => Ok(Operation::Mul(Mul {
                a: n.parse().context("no first number")?,
                b: rest
                    .split_once(')')
                    .ok_or(anyhow!("no closing brace"))?
                    .0
                    .parse()
                    .context("no second number")?,
            })),
            None => anyhow::bail!("no comma"),
        }
    } else if s[0..4] == *"do()" {
        return Ok(Operation::Do);
    } else if s[0..7] == *"don't()" {
        return Ok(Operation::Dont);
    } else {
        anyhow::bail!("no op")
    }
}

fn day03p1() {
    // let s = "xmul(2,4)%&mul[3,7]!@^do_not_mul(5,5)+mul(32,64]then(mul(11,8)mul(8,5))";
    let s = read_to_string("./src/day03/input.txt").unwrap();
    let end = s.len() - 7;
    let res: u32 = (0..end)
        .filter_map(|i| parser(&s[i..]).ok())
        .map(|op| match op {
            Operation::Mul(m) => m.res(),
            Operation::Do => 0,
            Operation::Dont => 0,
        })
        .sum();
    println!("day03p1\t{res}");
}

fn day03p2() {
    // let s = "xmul(2,4)&mul[3,7]!^don't()_mul(5,5)+mul(32,64](mul(11,8)undo()?mul(8,5))";
    let s = read_to_string("./src/day03/input.txt").unwrap();
    let end = s.len() - 7;
    let instructions: Vec<Operation> = (0..end).filter_map(|i| parser(&s[i..]).ok()).collect();
    let mut active = true;
    let mut res: u32 = 0;
    for i in instructions {
        match i {
            Operation::Do => active = true,
            Operation::Dont => active = false,
            Operation::Mul(m) => {
                if active {
                    res += m.res();
                }
            }
        }
    }
    println!("day03p2\t{res}");
}

mod test {
    #[test]
    fn test_day03p1() {
        super::day03p1();
    }
    #[test]
    fn test_day03p2() {
        super::day03p2();
    }
}
