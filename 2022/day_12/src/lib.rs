use std::collections::HashMap;

pub fn part_one(file: &str) -> i32 {
    let map = file
        .lines()
        .enumerate()
        .flat_map(|(y, row)| row.chars().enumerate().map(move |(x, val)| ((x, y), val)))
        .collect::<HashMap<(usize, usize), char>>();

    map.iter().map(|(point, val)| {
        
    })

    todo!()
}

pub fn part_two(_file: &str) -> i32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_test() {
        let f = std::fs::read_to_string("example.txt").unwrap();
        let result = part_one(&f);
        assert_eq!(result, 0);
    }

    #[test]
    fn part_two_test() {
        let f = std::fs::read_to_string("example.txt").unwrap();
        let result = part_two(&f);
        assert_eq!(result, 0);
    }
}
