pub fn part_one(file: &str) -> usize {
    let letters = file.chars().collect::<Vec<_>>();

    let first_unique_group = letters
        .windows(4)
        .enumerate()
        .filter(|(_, arr)| is_unique(arr))
        .collect::<Vec<_>>();

    first_unique_group.first().unwrap().0 + 4
}

pub fn part_two(file: &str) -> usize {
    let letters = file.chars().collect::<Vec<_>>();

    let first_unique_group = letters
        .windows(14)
        .enumerate()
        .filter(|(_, arr)| is_unique(arr))
        .collect::<Vec<_>>();

    first_unique_group.first().unwrap().0 + 14
}

fn main() {
    let arr = ['a', 'b', 'c'];
    println!("{}", is_unique(&arr))
}

fn is_unique(arr: &[char]) -> bool {
    !arr.iter()
        .enumerate()
        .any(|(i, v)| arr[i + 1..].contains(v))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_test() {
        let f = std::fs::read_to_string("example.txt").unwrap();
        let result = part_one(&f);
        assert_eq!(result, 7);
    }

    #[test]
    fn part_two_test() {
        let f = std::fs::read_to_string("example.txt").unwrap();
        let result = part_two(&f);
        assert_eq!(result, 19);
    }
}
