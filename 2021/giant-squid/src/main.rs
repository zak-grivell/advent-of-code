#![allow(dead_code)]
#![allow(unused_variables)]

use std::fs;

type Grid = [[i32; 5]; 5];
struct Data {
    numbers: Vec<i32>,
    grids: Vec<Grid>,
}

fn main() {
    let data = get_data();

    println!("winner {:?}", get_score_of_winner_board(&data));
    println!("looser {:?}", get_score_of_looser_board(&data));
}

fn get_data() -> Data {
    let f: String = fs::read_to_string("data.txt").unwrap();
    let i: Vec<&str> = f.split("\n\n").collect();
    let numbers: Vec<i32> = i[0].split(",").map(|x| x.parse().unwrap()).collect();
    let grids: Vec<Grid> = i[1..]
        .to_vec()
        .iter()
        .map(|v| {
            v.lines()
                .map(|v| {
                    v.split(" ")
                        .filter(|v| !v.is_empty())
                        .map(|v| v.replace(" ", "").parse().unwrap())
                        .collect::<Vec<i32>>()
                        .try_into()
                        .unwrap()
                })
                .collect::<Vec<[i32; 5]>>()
                .try_into()
                .unwrap()
        })
        .collect();

    Data { numbers, grids }
}

fn is_won(board: &Grid, called: &Vec<i32>) -> bool {
    let rows_w = board.iter().fold(false, |acc, cur| {
        let r = cur
            .iter()
            .fold(true, |a, c| if called.contains(c) { a } else { false });

        if r {
            true
        } else {
            acc
        }
    });

    let cols_w = (0..board[0].len())
        .map(|x| (0..board[0].len()).map(|y| board[y][x]).collect())
        .fold(false, |acc, cur: Vec<i32>| {
            let r = cur
                .iter()
                .fold(true, |a, c| if called.contains(c) { a } else { false });

            if r {
                true
            } else {
                acc
            }
        });
    rows_w || cols_w
}

fn get_score_of_winner_board(data: &Data) -> i32 {
    let r = data
        .numbers
        .iter()
        .fold((vec![], None), |(nums, board), i| {
            if board != None {
                return (nums, board);
            } else {
                let r: Vec<Grid> = data
                    .grids
                    .iter()
                    .filter(|v| is_won(v, &nums))
                    .map(|x| *x)
                    .collect();

                if r.is_empty() {
                    return ([nums, vec![*i]].concat(), None);
                } else {
                    return (nums, Some(r[0]));
                }
            }
        });

    let v = r.1.unwrap();

    let f: i32 = v.iter().flatten().filter(|x| !r.0.contains(x)).sum();

    f * r.0.last().unwrap()
}

fn get_score_of_looser_board(data: &Data) -> i32 {
    let (called_numbers, board) = data.numbers.iter().fold(
        (Vec::new(), data.grids.clone()),
        |(nums, grids), i| match grids.len() {
            1 => {
                if is_won(grids.first().unwrap(), &nums) {
                    (nums, grids)
                } else {
                    ([vec![*i], nums.clone()].concat(), grids)
                }
            }
            _ => ([vec![*i], nums.clone()].concat(), {
                grids
                    .iter()
                    .filter(|grid| !is_won(grid, &nums))
                    .map(|x| *x)
                    .collect()
            }),
        },
    );

    let board = board.first().unwrap();

    let sum: Vec<&i32> = board
        .iter()
        .flatten()
        .filter(|v| !called_numbers.contains(v))
        .collect();

    let last_called = called_numbers.first().unwrap();

    println!("{called_numbers:?}");

    println!("{last_called}");
    println!("{sum:?}");

    sum.iter().map(|v| *v).sum::<i32>() * last_called
}
