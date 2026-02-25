use std::collections::HashMap;
use std::fs;
use std::iter::Iterator;
use std::ops::RangeInclusive;

#[derive(Debug, Hash, PartialEq, Eq, Clone, Copy)]
struct Coordinate {
    x: isize,
    y: isize,
}

#[derive(Debug)]
enum Direction {
    Vertical,
    Horizontal,
    Diagonal,
}

#[derive(Debug)]
struct Line {
    start: Coordinate,
    end: Coordinate,
    direction: Direction,
    points: Vec<Coordinate>,
    x_range: Vec<isize>,
    y_range: Vec<isize>,
}

impl Line {
    fn new(start: Coordinate, end: Coordinate) -> Line {
        let direction = if start.x == end.x {
            Direction::Vertical
        } else if start.y == end.y {
            Direction::Horizontal
        } else {
            Direction::Diagonal
        };

        let x_range = Line::x_range(start, end);
        let y_range = Line::y_range(start, end);

        let points = Line::points(&x_range, &y_range);

        Line {
            start,
            end,
            direction,
            points,
            x_range,
            y_range,
        }
    }

    fn points(x_range: &Vec<isize>, y_range: &Vec<isize>) -> Vec<Coordinate> {
        if x_range.len() > y_range.len() {
            x_range
        } else {
            y_range
        }
        .iter()
        .enumerate()
        .map(|(i, _)| Coordinate {
            x: x_range
                .get(i)
                .unwrap_or_else(|| x_range.last().unwrap())
                .clone(),
            y: y_range
                .get(i)
                .unwrap_or_else(|| y_range.last().unwrap())
                .clone(),
        })
        .collect()
    }

    fn x_range(start: Coordinate, end: Coordinate) -> Vec<isize> {
        if start.x < end.x {
            (start.x..=end.x).collect()
        } else {
            (end.x..=start.x).rev().collect()
        }
    }

    fn y_range(start: Coordinate, end: Coordinate) -> Vec<isize> {
        if start.y < end.y {
            (start.y..=end.y).collect()
        } else {
            (end.y..=start.y).rev().collect()
        }
    }
}

fn get_data(file: &str) -> Vec<Line> {
    fn extract_coordinate(coord: &str) -> Coordinate {
        let coord: Vec<&str> = coord.split(",").collect();

        Coordinate {
            x: coord[0].parse().unwrap(),
            y: coord[1].parse().unwrap(),
        }
    }
    fs::read_to_string(file)
        .unwrap()
        .lines()
        .map(|line| {
            let coords: Vec<&str> = line.split(" -> ").collect();

            Line::new(extract_coordinate(coords[0]), extract_coordinate(coords[1]))
        })
        .collect()
}

fn main() {
    let data = get_data("data.txt");

    println!("{}", get_overlapping(data))
}

fn get_overlapping(data: Vec<Line>) -> i32 {
    data.iter()
        .fold(&mut HashMap::new(), |grid, line| {
            for point in line.points.clone() {
                let curr = grid.entry(point.clone()).or_insert(0).clone();
                grid.insert(point, curr + 1);
            }

            grid
        })
        .values()
        .fold(0, |acc, v| if v > &1 { acc + 1 } else { acc })
}
