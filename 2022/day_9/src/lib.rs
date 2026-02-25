use std::{collections::HashSet, ops::Add};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Point {
    x: i32,
    y: i32,
}

impl std::fmt::Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl Add for Point {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Move {
    direction: Direction,
    steps: usize,
}

impl From<&str> for Move {
    fn from(line: &str) -> Self {
        Move {
            direction: Direction::from(line.chars().next().unwrap()),
            steps: line.split_whitespace().last().unwrap().parse().unwrap(),
        }
    }
}

impl Move {
    fn to_points(self) -> Vec<Point> {
        vec![self.direction.to_point(); self.steps]
    }

    fn to_points_idx(self, tracker: usize) -> Vec<(usize, Point)> {
        vec![(tracker, self.direction.to_point()); self.steps]
    }
}

#[derive(Debug, Clone, Copy)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl From<char> for Direction {
    fn from(letter: char) -> Self {
        match letter {
            'R' => Self::Right,
            'L' => Self::Left,
            'D' => Self::Down,
            'U' => Self::Up,
            _ => panic!(),
        }
    }
}

impl Direction {
    fn to_point(self) -> Point {
        match self {
            Self::Down => Point { x: 0, y: -1 },
            Self::Left => Point { x: -1, y: 0 },
            Self::Right => Point { x: 1, y: 0 },
            Self::Up => Point { x: 0, y: 1 },
        }
    }
}

pub fn part_one(file: &str) -> usize {
    file.lines()
        .map(Move::from)
        .flat_map(|m| m.to_points())
        .scan(
            (Point { x: 0, y: 0 }, Point { x: 0, y: 0 }),
            |(head_pos, tail_pos), m| {
                let previous = *head_pos;
                *head_pos = m + *head_pos;
                if head_pos.x - tail_pos.x > 1
                    || head_pos.x - tail_pos.x < -1
                    || head_pos.y - tail_pos.y > 1
                    || head_pos.y - tail_pos.y < -1
                {
                    *tail_pos = previous;
                }

                println!("head_pos: {:?}, tail_pos: {:?}", head_pos, tail_pos);
                Some(*tail_pos)
            },
        )
        .collect::<HashSet<_>>()
        .len()
}

pub fn part_two(file: &str) -> usize {
    file.lines()
        .map(Move::from)
        .enumerate()
        .flat_map(|(i, m)| m.to_points_idx(i))
        .scan(
            vec![Point { x: 0, y: 0 }; 10],
            |knots, (tracker, next_move)| {
                let last_position = knots.clone();

                knots[0] = next_move + knots[0];
                println!("{} {} {}", tracker, next_move, knots[0]);

                let mut changed = knots.clone();

                for (i, point) in knots[1..].iter().enumerate() {
                    let comp = changed[i];

                    if comp.x - point.x > 1
                        || comp.x - point.x < -1
                        || comp.y - point.y > 1
                        || comp.y - point.y < -1
                    {
                        changed[i + 1] = last_position[i]
                    }
                }
                // println!("{:?} {:?}", knots, &changed);

                *knots = changed;

                Some(*knots.last().unwrap())
            },
        )
        .collect::<HashSet<_>>()
        .len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_test() {
        let f = std::fs::read_to_string("examplept1.txt").unwrap();
        let result = part_one(&f);
        assert_eq!(result, 13);
    }

    #[test]
    fn part_two_test() {
        let f = std::fs::read_to_string("examplept2.txt").unwrap();
        let result = part_two(&f);
        assert_eq!(result, 36);
    }
}
