use std::{collections::HashMap, fs};

#[derive(Debug, Clone, Copy)]
enum Direction {
    Open,
    Close,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]

enum BracketType {
    Parentheses,
    Square,
    Angle,
    Curly,
}

#[derive(Debug, Clone)]
struct Bracket {
    bracket_type: BracketType,
    direction: Direction,
}

impl Bracket {
    fn from_char(char: char) -> Bracket {
        match char {
            '(' => Bracket {
                bracket_type: BracketType::Parentheses,
                direction: Direction::Open,
            },
            ')' => Bracket {
                bracket_type: BracketType::Parentheses,
                direction: Direction::Close,
            },
            '[' => Bracket {
                bracket_type: BracketType::Square,
                direction: Direction::Open,
            },
            ']' => Bracket {
                bracket_type: BracketType::Square,
                direction: Direction::Close,
            },
            '<' => Bracket {
                bracket_type: BracketType::Angle,
                direction: Direction::Open,
            },
            '>' => Bracket {
                bracket_type: BracketType::Angle,
                direction: Direction::Close,
            },
            '{' => Bracket {
                bracket_type: BracketType::Curly,
                direction: Direction::Open,
            },
            '}' => Bracket {
                bracket_type: BracketType::Curly,
                direction: Direction::Close,
            },
            _ => panic!("Invalid bracket type"),
        }
    }

    fn to_char(&self) -> char {
        match (self.bracket_type, self.direction) {
            (BracketType::Parentheses, Direction::Open) => '(',
            (BracketType::Parentheses, Direction::Close) => ')',
            (BracketType::Square, Direction::Open) => '[',
            (BracketType::Square, Direction::Close) => ']',
            (BracketType::Curly, Direction::Open) => '{',
            (BracketType::Curly, Direction::Close) => '}',
            (BracketType::Angle, Direction::Open) => '<',
            (BracketType::Angle, Direction::Close) => '>',
        }
    }
}

fn get_data(path: &str) -> Vec<Vec<Bracket>> {
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(|line| line.chars().map(Bracket::from_char).collect::<Vec<_>>())
        .collect()
}

fn get_corrupted(data: Vec<Vec<Bracket>>) -> i32 {
    data.iter()
        .map(|line| {
            let mut expected = Vec::new();

            for bracket in line.iter() {
                match bracket.direction {
                    Direction::Open => expected.push(bracket),
                    Direction::Close => {
                        if let Some(b) = expected.last() {
                            if b.bracket_type == bracket.bracket_type {
                                expected.pop();
                            } else {
                                return match bracket.bracket_type {
                                    BracketType::Parentheses => 3,
                                    BracketType::Square => 57,
                                    BracketType::Angle => 25137,
                                    BracketType::Curly => 1197,
                                };
                            }
                        }
                    }
                }
            }

            0
        })
        .sum()
}

fn get_unfinished(data: Vec<Vec<Bracket>>) -> i64 {
    let non_cor: Vec<Vec<Bracket>> = data
        .iter()
        .filter(|line| {
            let mut expected = Vec::new();

            for bracket in line.iter() {
                match bracket.direction {
                    Direction::Open => expected.push(bracket),
                    Direction::Close => {
                        if let Some(b) = expected.last() {
                            if b.bracket_type == bracket.bracket_type {
                                expected.pop();
                            } else {
                                return false;
                            }
                        }
                    }
                }
            }

            true
        })
        .cloned()
        .collect();
    let mut unfin: Vec<i64> = non_cor
        .iter()
        .map(|line| {
            let mut opened = Vec::new();

            for bracket in line.iter() {
                match bracket.direction {
                    Direction::Open => {
                        opened.push(bracket);
                    }
                    Direction::Close => {
                        opened.pop();
                    }
                };
            }

            opened.reverse();

            let x = opened
                .iter()
                .map(|v| match v.bracket_type {
                    BracketType::Parentheses => 1i64,
                    BracketType::Square => 2i64,
                    BracketType::Curly => 3i64,
                    BracketType::Angle => 4i64,
                })
                .fold(0i64, |acc, v| {
                    println!("{} {}", acc, v);
                    (acc * 5i64) + v
                });

            println!(
                "{x}, {}",
                line.iter()
                    .map(Bracket::to_char)
                    .fold(String::new(), |acc, v| {
                        let mut n = acc;
                        n.push(v);
                        n
                    })
            );

            x
        })
        .collect::<Vec<_>>();

    unfin.sort();

    return *unfin.get((unfin.len() - 1) / 2).unwrap();

    // for x in unfin.iter().map(|v| {
    //     v.iter().map(|e| e.to_char()).fold(String::new(), |acc, v| {
    //         let mut n = acc;
    //         n.push(v);
    //         n
    //     })
    // }) {
    //     println!("{}", x)
    // }
}

fn main() {
    let data = get_data("data.txt");
    // let corrupted = get_corrupted(data.clone());
    let unfin = get_unfinished(data);
    println!("{}", unfin);
}
