use colored::Colorize;
use std::{collections::HashMap, fs, ops::Add};

#[derive(PartialEq, Eq, Hash, Clone, Debug, Copy)]
struct Point {
    x: i32,
    y: i32,
}

impl Add<Point> for Point {
    type Output = Point;
    fn add(self, rhs: Point) -> Self::Output {
        Point {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

#[derive(Clone, Debug)]
struct Octopus {
    energy: i32,
}

#[derive(Clone)]
struct Grid {
    map: HashMap<Point, Octopus>,
    blinks: i32,
}

impl std::fmt::Display for Grid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f,"  | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 |\n-------------------------------------------").unwrap();
        for x in 0..=9 {
            write!(f, "{} ", x).unwrap();
            for y in 0..=9 {
                match self.map.get(&Point { x, y }) {
                    Some(x) => {
                        if x.energy == 0 {
                            write!(f, "| {} ", x.energy.to_string().bold().red()).unwrap();
                        } else if x.energy == 10 {
                            write!(f, "|{} ", x.energy).unwrap();
                        } else {
                            write!(f, "| {} ", x.energy).unwrap();
                        }
                    }
                    None => {
                        panic!("no point for ({}, {})", x, y)
                    }
                }
            }
            writeln!(f, "|").unwrap();
        }

        write!(f, "hits {}", self.blinks)
    }
}

impl Grid {
    fn do_loop(&mut self) {
        for (point, octo) in self.map.clone() {
            self.map.insert(
                point,
                Octopus {
                    energy: octo.energy + 1,
                },
            );
            if octo.energy > 8 {
                const POINTS: [Point; 9] = [
                    Point { x: -1, y: 1 },
                    Point { x: 0, y: 1 },
                    Point { x: 1, y: 1 },
                    Point { x: -1, y: 0 },
                    Point { x: 0, y: 0 },
                    Point { x: 1, y: 0 },
                    Point { x: -1, y: -1 },
                    Point { x: 0, y: -1 },
                    Point { x: 1, y: -1 },
                ];

                for modifier in POINTS {
                    let new_point = point + modifier;
                    println!("{} {}", new_point.x, new_point.y);
                    if self.map.contains_key(&new_point)
                        && self.map.get(&new_point).unwrap().energy != 0
                    {
                        self.map.insert(new_point + modifier, Octopus { energy: 0 });
                        self.blinks += 1;
                    }
                }
            }
        }
    }
}

fn get_data(path: &str) -> Grid {
    Grid {
        map: fs::read_to_string(path)
            .unwrap()
            .lines()
            .enumerate()
            .flat_map(|(y, line)| {
                line.chars().enumerate().map(move |(x, c)| {
                    (
                        Point {
                            x: y as i32,
                            y: x as i32,
                        },
                        Octopus {
                            energy: c.to_digit(10).unwrap() as i32,
                        },
                    )
                })
            })
            .collect(),
        blinks: 0,
    }
}

fn main() {
    let mut data = get_data("example.txt");

    println!("{} \n \n", data);

    for _ in 0..=1 {
        data.do_loop();
        println!("{} \n \n", data);
    }
}
