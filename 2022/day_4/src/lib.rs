use std::ops::RangeInclusive;

pub fn part_one(file: &str) -> i32 {
    file.lines()
        .map(Pair::from)
        .filter(|v| v.fully_overlaps())
        .count() as i32
}

pub fn part_two(file: &str) -> i32 {
    file.lines()
        .map(Pair::from)
        .filter(|v| v.partly_overlap())
        .count() as i32
}

#[derive(Clone, Debug)]
struct Elf {
    range: RangeInclusive<i32>,
}

impl From<&str> for Elf {
    fn from(range: &str) -> Elf {
        let split = range
            .split('-')
            .map(|v| v.parse::<i32>().unwrap())
            .collect::<Vec<_>>();

        Elf {
            range: *split.first().unwrap()..=*split.last().unwrap(),
        }
    }
}

impl Elf {
    fn full_contains(&self, other: Elf) -> bool {
        self.range.start() <= other.range.start() && self.range.end() >= other.range.end()
    }

    fn contains(&self, other: Elf) -> bool {
        self.clone().range.any(|v| other.clone().range.contains(&v))
    }
}

#[derive(Debug)]
struct Pair(Elf, Elf);

impl From<&str> for Pair {
    fn from(line: &str) -> Self {
        let elves = line.split(',').map(Elf::from).collect::<Vec<_>>();

        let first = elves.first().unwrap().clone();
        let second = elves.last().unwrap().clone();

        Self(first, second)
    }
}

impl Pair {
    fn fully_overlaps(&self) -> bool {
        self.0.full_contains(self.1.clone()) || self.1.full_contains(self.0.clone())
    }

    fn partly_overlap(&self) -> bool {
        self.0.contains(self.1.clone()) || self.1.contains(self.0.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_test() {
        let f = std::fs::read_to_string("example.txt").unwrap();
        let result = part_one(&f);
        assert_eq!(result, 2);
    }

    #[test]
    fn part_two_test() {
        let f = std::fs::read_to_string("example.txt").unwrap();
        let result = part_two(&f);
        assert_eq!(result, 4);
    }
}
