pub fn part_one(file: &str) -> i32 {
    file.split("\n\n")
        .map(|v| v.lines().map(|line| line.parse::<i32>().unwrap()).sum())
        .max()
        .unwrap()
}

pub fn part_two(file: &str) -> i32 {
    let mut data: Vec<i32> = file
        .split("\n\n")
        .map(|v| v.lines().map(|line| line.parse::<i32>().unwrap()).sum())
        .collect();

    data.sort();

    data.iter().rev().take(3).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_test() {
        let f = std::fs::read_to_string("example.txt").unwrap();
        let result = part_one(&f);
        assert_eq!(result, 24000);
    }

    #[test]
    fn part_two_test() {
        let f = std::fs::read_to_string("example.txt").unwrap();
        let result = part_two(&f);
        assert_eq!(result, 45000);
    }
}
