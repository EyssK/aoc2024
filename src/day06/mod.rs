use anyhow::Context;

use super::day04::Table;

const TEST_TABLE: &str = "\
....#.....
.........#
..........
..#.......
.......#..
..........
.#..^.....
........#.
#.........
......#...\
";

const WALL: char = '#';
const PASSED: char = 'X';

#[derive(Debug)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl TryFrom<char> for Direction {
    type Error = anyhow::Error;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '^' => Ok(Direction::Up),
            'v' => Ok(Direction::Down),
            '<' => Ok(Direction::Left),
            '>' => Ok(Direction::Right),
            _ => Err(anyhow::anyhow!("Cannot parse")),
        }
    }
}

impl From<Direction> for char {
    fn from(val: Direction) -> Self {
        (&val).into()
    }
}

impl From<&Direction> for char {
    fn from(val: &Direction) -> Self {
        match val {
            Direction::Up => '^',
            Direction::Down => 'v',
            Direction::Left => '<',
            Direction::Right => '>',
        }
    }
}

impl Direction {
    fn turn_right(&self) -> Direction {
        match self {
            Direction::Up => Direction::Right,
            Direction::Down => Direction::Left,
            Direction::Left => Direction::Up,
            Direction::Right => Direction::Down,
        }
    }
}

#[derive(Clone, Debug)]
struct Position {
    i: usize,
    j: usize,
}

impl From<(i32, i32)> for Position {
    fn from(value: (i32, i32)) -> Self {
        Position {
            i: value.0.try_into().expect("negative i"),
            j: value.1.try_into().expect("negative j"),
        }
    }
}

#[derive(Debug)]
struct Guard {
    pos: Position,
    dir: Direction,
    t: Table,
}

impl Guard {
    /// Some if a guard is found, None otherwise
    fn new(t: Table) -> Option<Self> {
        [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ]
        .iter()
        .filter_map(|d| t.search_letter(d.into()))
        .next()
        .map(|pos| Guard {
            dir: t.get(pos.0, pos.1).unwrap().try_into().unwrap(),
            pos: Position { i: pos.0, j: pos.1 },
            t,
        })
    }

    /// return None if in front is out ouf the Table
    fn in_front_of(&self) -> Option<Position> {
        let (i, j) = (self.pos.i as i32, self.pos.j as i32);
        let moved = match self.dir {
            Direction::Up => (i, j - 1),
            Direction::Down => (i, j + 1),
            Direction::Left => (i - 1, j),
            Direction::Right => (i + 1, j),
        };
        if self.t.in_range(moved.0, moved.1) {
            Some(Position::from(moved))
        } else {
            None
        }
    }

    fn step(&mut self) -> bool {
        match self.in_front_of() {
            Some(in_front) => {
                if self
                    .t
                    .check_letter(WALL, in_front.i as i32, in_front.j as i32)
                {
                    // turn
                    self.dir = self.dir.turn_right();
                    true
                } else {
                    // step forward
                    if let Err(e) = self.t.set(PASSED, self.pos.i, self.pos.j).context(format!(
                        "Bad position when step forward\nForward {:?}\n{}",
                        in_front, self
                    )) {
                        panic!("{}", e)
                    }
                    self.pos = in_front;
                    true
                }
            }
            None => {
                self.t
                    .set(PASSED, self.pos.i, self.pos.j)
                    .unwrap_or_else(|_| panic!("Bad position on the edge\n{}", self));
                false
            }
        }
    }

    /// step until guard is out
    pub fn run(&mut self) {
        loop {
            if !self.step() {
                break;
            }
        }
    }
}

impl std::fmt::Display for Guard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "{:?} {:?}", self.pos, self.dir);
        write!(f, "{}", self.t)
    }
}

mod test {
    use std::path::Path;

    use crate::{
        day04::Table,
        day06::{Guard, PASSED, TEST_TABLE},
    };

    #[test]
    fn test_table_part1() {
        let t = Table::from(TEST_TABLE);
        println!("{}", t);
        let mut g = Guard::new(t).expect("Cannot find initial guard position");

        g.run();
        println!("{}", g.t);
        let res = g.t.data.chars().filter(|l| *l == PASSED).count();
        println!("{}", res);
    }

    #[test]
    fn part1() {
        let t = Table::try_from(Path::new("./src/day06/input")).unwrap();
        let mut g = Guard::new(t).expect("Cannot find initial guard position");
        g.run();
        let res = g.t.data.chars().filter(|l| *l == PASSED).count();
        println!("{}", res);
    }
}
