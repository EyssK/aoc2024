use std::collections::HashSet;

use super::day04::Table;
use anyhow::Context;
use rayon;

use rayon::prelude::*;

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

#[derive(Debug, PartialEq)]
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
    visited_once: HashSet<(usize, usize)>,
    visited_twice: HashSet<(usize, usize)>,
    visited_thrice: HashSet<(usize, usize)>,
}

#[derive(Debug, PartialEq)]
enum State {
    Running,
    Escaped,
    Looping,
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
            visited_once: HashSet::new(),
            visited_twice: HashSet::new(),
            visited_thrice: HashSet::new(),
        })
    }

    /// Add a wall on the provided hashset and return a ParallelIterator<Guard>
    fn iter_add_wall(t: Table, v: HashSet<(usize, usize)>) -> impl ParallelIterator<Item = Self> {
        println!("Iterating over [{}] Tables", v.len());
        v.into_par_iter().filter_map(move |(i, j)| {
            let mut t = t.clone();
            let v = t.get(i, j).unwrap();
            if (v == WALL) {
                None
            } else {
                t.set(WALL, i, j);
                Guard::new(t)
            }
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

    fn step(&mut self) -> State {
        let pos = (self.pos.i, self.pos.j);
        match self.in_front_of() {
            Some(in_front) => {
                if self
                    .t
                    .check_letter(WALL, in_front.i as i32, in_front.j as i32)
                {
                    // turn
                    self.dir = self.dir.turn_right();
                    State::Running
                } else {
                    // step forward
                    // Count number of time we visited this pos
                    // If we visited a fourth time (one per direction) -> it is looping
                    if self.visited_thrice.contains(&pos) {
                        return State::Looping;
                    } else if self.visited_twice.contains(&pos) {
                        self.visited_thrice.insert(pos);
                    } else if self.visited_once.contains(&pos) {
                        self.visited_twice.insert(pos);
                    } else {
                        self.visited_once.insert(pos);
                    }

                    self.pos = in_front;
                    State::Running
                }
            }
            None => {
                self.visited_once.insert(pos);
                State::Escaped
            }
        }
    }

    /// step until guard is out or looping
    pub fn run(&mut self) -> State {
        loop {
            let state = self.step();
            match state {
                State::Running => continue,
                State::Escaped => return State::Escaped,
                State::Looping => return State::Looping,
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
    use std::{fs::File, io::Read, path::Path};

    use rayon::iter::ParallelIterator;

    use crate::{
        day04::Table,
        day06::{Guard, State, TEST_TABLE},
    };

    #[test]
    fn test_table_part1() {
        let t = Table::from(TEST_TABLE);
        println!("{}", t);
        let mut g = Guard::new(t).expect("Cannot find initial guard position");

        g.run();
        println!("{}", g.t);
        let res = g.visited_once.len();
        println!("{}", res);
    }

    #[test]
    fn part1() {
        let t = Table::try_from(Path::new("./src/day06/input")).unwrap();
        let mut g = Guard::new(t).expect("Cannot find initial guard position");
        g.run();
        let res = g.visited_once.len();
        println!("{}", res);
    }

    #[test]
    fn test_table_part2() {
        let t = Table::from(TEST_TABLE);
        // run once to get all visited positions
        let mut g = Guard::new(t.clone()).expect("Cannot find initial guard position");
        g.run();

        let res = Guard::iter_add_wall(t, g.visited_once)
            .map(|mut g| g.run())
            .filter(|s| *s == State::Looping)
            .count();
        println!("{:?}", res);
    }

    #[test]
    fn part2() {
        let t = Table::try_from(Path::new("./src/day06/input")).unwrap();
        // run once to get all visited positions
        let mut g = Guard::new(t.clone()).expect("Cannot find initial guard position");
        g.run();

        let res = Guard::iter_add_wall(t, g.visited_once)
            .map(|mut g| g.run())
            .filter(|s| *s == State::Looping)
            .count();
        println!("{:?}", res);
    }
}
