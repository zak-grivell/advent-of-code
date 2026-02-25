use std::collections::HashMap;

pub fn part_one(file: &str) -> usize {
    let grid = file
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .map(move |(x, char)| ((x, y), char.to_digit(10).unwrap()))
        })
        .collect::<HashMap<_, _>>();

    let rows = file.lines().count();
    let columns = file.lines().map(|line| line.len()).max().unwrap();

    grid.iter()
        .filter(|((x, y), value)| {
            let above = (0..*y)
                .filter_map(|y| grid.get(&(*x, y)))
                .all(|other| other < value);

            let bellow = (*y + 1..rows)
                .filter_map(|y| grid.get(&(*x, y)))
                .all(|other| other < value);

            let left = (0..*x)
                .filter_map(|x| grid.get(&(x, *y)))
                .all(|other| other < value);

            let right = (*x + 1..columns)
                .filter_map(|x| grid.get(&(x, *y)))
                .all(|other| other < value);

            above || bellow || left || right
        })
        .count()
}

fn find_score(ar: impl Iterator<Item = bool>) -> usize {
    let mut score = 0;
    for i in ar {
        if i {
            score += 1;
        } else {
            return score + 1;
        }
    }
    score
}

pub fn part_two(file: &str) -> usize {
    let grid = file
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .map(move |(x, char)| ((x, y), char.to_digit(10).unwrap()))
        })
        .collect::<HashMap<_, _>>();

    let rows = file.lines().count();
    let columns = file.lines().map(|line| line.len()).max().unwrap();

    grid.iter()
        .map(|((x, y), value)| {
            let up_view = find_score(
                (0..*y)
                    .rev()
                    .filter_map(|y| grid.get(&(*x, y)))
                    .map(|other| other < value),
            );

            let bellow = find_score(
                (*y + 1..rows)
                    .filter_map(|y| grid.get(&(*x, y)))
                    .map(|other| other < value),
            );

            let left = find_score(
                (0..*x)
                    .rev()
                    .filter_map(|x| grid.get(&(x, *y)))
                    .map(|other| other < value),
            );

            let right = find_score(
                (*x + 1..columns)
                    .filter_map(|x| grid.get(&(x, *y)))
                    .map(|other| other < value),
            );

            up_view * bellow * left * right
        })
        .max()
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_test() {
        let f = std::fs::read_to_string("example.txt").unwrap();
        let result = part_one(&f);
        assert_eq!(result, 21);
    }

    #[test]
    fn part_two_test() {
        let f = std::fs::read_to_string("example.txt").unwrap();
        let result = part_two(&f);
        assert_eq!(result, 8);
    }
}
