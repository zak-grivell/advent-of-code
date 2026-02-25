fn find_sise_of_dir(lines: &[&str], num: usize) -> i32 {
    let mut ins = 1;
    let mut outs = 0;
    let looking = &lines[num + 1..];
    let mut score = 0;

    for line in looking {
        if ins == outs {
            return score;
        } else if line.contains("..") {
            outs += 1
        } else if line.contains("$ cd") && !line.contains("..") {
            ins += 1
        } else if !line.contains('$') && !line.contains("dir") {
            let arr = line.split_whitespace().collect::<Vec<_>>();
            score += arr.first().unwrap().parse::<i32>().unwrap();
        }
    }

    score
}

pub fn part_one(file: &str) -> i32 {
    let lines = file.lines().collect::<Vec<_>>();

    lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.contains("$ cd") && !line.contains(".."))
        .map(|(num, _)| find_sise_of_dir(&lines, num))
        .filter(|v| v < &100000)
        .sum()
}

pub fn part_two(file: &str) -> i32 {
    let lines = file.lines().collect::<Vec<_>>();

    let scores = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.contains("$ cd") && !line.contains(".."))
        .map(|(num, _)| find_sise_of_dir(&lines, num))
        .collect::<Vec<_>>();

    let needed = 30000000 - (70000000 - scores.iter().max().unwrap());

    *scores.iter().filter(|v| v >= &&needed).min().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_test() {
        let f = std::fs::read_to_string("example.txt").unwrap();
        let result = part_one(&f);
        assert_eq!(result, 95437);
    }

    #[test]
    fn part_two_test() {
        let f = std::fs::read_to_string("example.txt").unwrap();
        let result = part_two(&f);
        assert_eq!(result, 24933642);
    }
}
