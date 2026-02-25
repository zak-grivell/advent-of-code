use std::{collections::{BTreeMap, HashMap}, panic, cmp::Ordering};
use itertools::Itertools;

fn main() {
    let input = include_str!("../input.txt");

    println!("part one result {}", part_one(input));
    println!("part two n n   result {}", part_two(input));
}

#[derive(Debug)]
enum Item {
    Number(char),
    Symbol(char),
    Nothing,
}

fn read_data(input: &str) -> Vec<Vec<Item>> {
    input.lines().map(|line| {
        let x = line.chars().map(|c| match c {
            v if v.is_ascii_digit() => Item::Number(v),
            '.' => Item::Nothing,
            v => Item::Symbol(v),
        }).collect::<Vec<_>>();

        x
    }).collect()
}

fn get_point_from_vec((x,y): (i32, i32), data: &[Vec<Item>]) -> Option<&Item> {
    if x < 0 || y < 0 || y >= data.len() as i32 || x >= data[0].len() as i32 {
        None
    } else {
        Some(&data[y as usize][x as usize])
    }
}

fn has_char_around((x,y): (i32, i32), data: &[Vec<Item>]) -> bool {
    if let Some(item) = get_point_from_vec((x-1, y+1), data) {
        if matches!(item, Item::Symbol(_)) {
            return true;
        }
    }

    if let Some(item) = get_point_from_vec((x, y+1), data) {
        if matches!(item, Item::Symbol(_)) {
            return true;
        }
    }

    if let Some(item) = get_point_from_vec((x + 1, y+1), data) {
        if matches!(item, Item::Symbol(_)) {
            return true;
        }
    }

    if let Some(item) = get_point_from_vec((x-1, y-1), data) {
        if matches!(item, Item::Symbol(_)) {
            return true;
        }
    }

    if let Some(item) = get_point_from_vec((x, y-1), data) {
        if matches!(item, Item::Symbol(_)) {
            return true;
        }
    }

    if let Some(item) = get_point_from_vec((x + 1, y-1), data) {
        if matches!(item, Item::Symbol(_)) {
            return true;
        }
    }

    if let Some(item) = get_point_from_vec((x + 1, y), data) {
        if matches!(item, Item::Symbol(_)) {
            return true;
        }
    }

    if let Some(item) = get_point_from_vec((x - 1, y), data) {
        if matches!(item, Item::Symbol(_)) {
            return true;
        }
    }

    false
}

fn points_around((x, y): (i32, i32)) -> Vec<(i32, i32)> {
    vec![
        (x - 1, y +1 ), (x, y+1), (x+1, y+1),
        (x-1, y), (x+1, y),
        (x-1, y - 1), (x, y -1), (x + 1, y - 1)
    ]
}

fn part_one(input: &str) -> i32 {
    let data = read_data(input);
    let mut current_numbers = Vec::new();
    let mut is_valid = false;
    let mut total = 0;

    for (y, row) in data.iter().enumerate() {
        for (x, item) in row.iter().enumerate() {

            if  matches!(item, Item::Number(_)) {
                current_numbers.push((x,y));

                if has_char_around((x as i32,y as i32), &data) {
                    is_valid = true
                }
            } else {
                if is_valid {
                    let cur = current_numbers
                    .iter()
                    .map(|(x,y)| match data[*y][*x] { Item::Number(num) => num, _ => panic!("wtf")})
                    .collect::<String>()
                    .parse::<i32>()
                    .unwrap();

                    println!("{}", cur);

                    total += cur;
                }

                current_numbers.clear();
                is_valid = false;
            }
        }
        if is_valid {
            let cur = current_numbers
            .iter()
            .map(|(x,y)| match data[*y][*x] { Item::Number(num) => num, _ => panic!("wtf")})
            .collect::<String>()
            .parse::<i32>()
            .unwrap();

            total += cur;
        }

        current_numbers.clear();
        is_valid = false;
    }

    total
}

fn part_two(input: &str) -> i32 {
    let data = read_data(input);
    let mut current_numbers = Vec::new();
    let mut is_valid = false;
    let mut number_points = HashMap::new();

    for (y, row) in data.iter().enumerate() {
        for (x, item) in row.iter().enumerate() {

            if  matches!(item, Item::Number(_)) {
                current_numbers.push((x,y));

                if has_char_around((x as i32,y as i32), &data) {
                    is_valid = true
                }
            } else {
                if is_valid {
                    let cur = current_numbers
                    .iter()
                    .map(|(x,y)| match data[*y][*x] { Item::Number(num) => num, _ => panic!("wtf")})
                    .collect::<String>()
                    .parse::<i32>()
                    .unwrap();

                    for (x, y) in &current_numbers {
                        number_points.insert((*x as i32, *y as i32), cur);
                    }
                }

                current_numbers.clear();
                is_valid = false;
            }
        }
        if is_valid {
            let cur = current_numbers
                    .iter()
                    .map(|(x,y)| match data[*y][*x] { Item::Number(num) => num, _ => panic!("wtf")})
                    .collect::<String>()
                    .parse::<i32>()
                    .unwrap();

                    for (x, y) in &current_numbers {
                        number_points.insert((*x as i32, *y as i32), cur);
                    }
        }

        current_numbers.clear();
        is_valid = false;
    }

    let mut total = 0;

    for (y, row) in data.iter().enumerate() {
        for (x, item) in row.iter().enumerate() {
            dbg!(item);
            if matches!(item, Item::Symbol(c) if *c == '*') {
                let nums_around  = points_around((x as i32, y as i32)).iter().filter_map(|point: &(i32, i32)| {
                    number_points.get(point)
                }).unique().collect::<Vec<_>>();

                dbg!(&nums_around);

                match nums_around.len().cmp(&2) {
                    Ordering::Greater => {
                        panic!("wtf")
                    },
                    Ordering::Less => {},
                    Ordering::Equal => {
                        total += nums_around[0] * nums_around[1]
                    }
                }
            }
        }
    }

    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_test() {
        let input = "467..114..
...*......
..35..633.
......#...
617*......
.....+.58.
..592.....
......755.
...$.*....
.664.598..";
        assert_eq!(part_one(input), 4361);
    }

    #[test]
    fn part_one_test_2() {
        let input = "12.......*..
+.........34
.......-12..
..78........
..*....60...
78.........9
.5.....23..$
8...90*12...
............
2.2......12.
.*.........*
1.1..503+.56";
        assert_eq!(part_one(input), 925);
    }

    #[test]
    fn part_two_test() {
        let input = "467..114..
...*......
..35..633.
......#...
617*......
.....+.58.
..592.....
......755.
...$.*....
.664.598..";
        assert_eq!(part_two(input), 467835);
    }
}
