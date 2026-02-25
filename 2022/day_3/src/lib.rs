#![feature(iter_array_chunks)]

use std::collections::HashMap;

fn get_nums() -> HashMap<char, i32> {
    ('a'..='z')
        .chain('A'..='Z')
        .enumerate()
        .map(|(idx, val)| (val, idx as i32 + 1))
        .collect()
}

pub fn part_one(file: &str) -> i32 {
    let num_map = get_nums();
    file.lines()
        .map(BackPack::from)
        .map(|back_pack| back_pack.find_duplicate_within())
        .filter_map(|chr| num_map.get(&chr))
        .sum()
}

pub fn part_two(file: &str) -> i32 {
    let num_map = get_nums();

    file.lines().map(BackPack::from)
        .array_chunks::<3>().map(|[first, second, third]| {
            first.find_duplicate_in_group(second, third)
        })
        .filter_map(|chr| num_map.get(&chr))
        .sum()
}

struct BackPack(String, String);

impl From<&str> for BackPack {
    fn from(string: &str) -> Self {
        let (one, two) = string.split_at(string.len() / 2);
        Self(one.into(), two.into())
    }
}

impl BackPack {
    fn find_duplicate_within(&self) -> char {
        self.0.chars()
            .filter(|c| self.1.contains(&c.to_string()))
            .last()
            .unwrap()
    }

    fn chars(&self) -> Vec<char>  {
       self.0.chars().chain(self.1.chars()).collect()
    }

    fn find_duplicate_in_group(&self, second: BackPack, third: BackPack) -> char {
        self.chars().iter().filter(|v| second.chars().contains(v) && third.chars().contains(v)).cloned().last().unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_test() {
        let f = std::fs::read_to_string("example_1.txt").unwrap();
        let result = part_one(&f);
        assert_eq!(result, 157);
    }

    #[test]
    fn part_two_test() {
        let f = std::fs::read_to_string("example_2.txt").unwrap();
        let result = part_two(&f);
        assert_eq!(result, 70);
    }
}
