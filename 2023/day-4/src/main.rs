use itertools::Itertools;

fn main() {
    let input = include_str!("../input.txt");

    println!("part one result {}", part_one(input));
    println!("part two result {}", part_two(input));
}

#[derive(Debug)]
struct Card {
    number: i32,
    winning_numbers: Vec<i32>,
    held_numbers: Vec<i32>,
}

impl From<&str> for Card {
    fn from(line: &str) -> Self {
        let s = line.split(':').collect::<Vec<_>>();

        let n = s[1].split('|').collect::<Vec<_>>();

        println!("{}",s[0]);

        Card {
            number: s[0].replace("Card ", "").replace(" ", "").parse::<i32>().unwrap(),
            winning_numbers: n[0].split_ascii_whitespace().map(str::parse).filter_map(Result::ok).collect(),
            held_numbers: n[1].split_ascii_whitespace().map(str::parse).filter_map(Result::ok).collect(),
        }
    }
}

impl Card {
    fn matches(self) -> u32 {
        self.winning_numbers
            .iter()
            .merge(self.held_numbers.iter())
            .duplicates()
            .count() as u32
    }
}

fn part_one(input: &str) -> i32 {
    input
        .lines()
        .map(Card::from)
        .map(Card::matches)
        .filter(|match_number| *match_number > 0)
        .map(|match_number| 2_i32.pow(match_number - 1))
        .sum()
}

fn part_two(input: &str) -> u32 {
    input
        .lines()
        .map(Card::from)
        .map(Card::matches)
        .enumerate()
        .fold((0, vec![1; 208]), |(total, multipliers), (index, count) | {

            let mut changed_multiplier: Vec<u32> = multipliers.clone();

            for i in index + 1..=index+count as usize {
                if let Some(num) = changed_multiplier.get_mut(i) {
                    *num += multipliers.get(index).unwrap_or(&1);
                }
            }

            (total + multipliers.get(index).unwrap_or(&1), changed_multiplier.clone())
        }).0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_test() {
        let input = "Card 1: 41 48 83 86 17 | 83 86  6 31 17  9 48 53
Card 2: 13 32 20 16 61 | 61 30 68 82 17 32 24 19
Card 3:  1 21 53 59 44 | 69 82 63 72 16 21 14  1
Card 4: 41 92 73 84 69 | 59 84 76 51 58  5 54 83
Card 5: 87 83 26 28 32 | 88 30 70 12 93 22 82 36
Card 6: 31 18 13 56 72 | 74 77 10 23 35 67 36 11";
        assert_eq!(part_one(input), 13);
    }

    #[test]
    fn part_two_test() {
        let input = "Card 1: 41 48 83 86 17 | 83 86  6 31 17  9 48 53
        Card 2: 13 32 20 16 61 | 61 30 68 82 17 32 24 19
        Card 3:  1 21 53 59 44 | 69 82 63 72 16 21 14  1
        Card 4: 41 92 73 84 69 | 59 84 76 51 58  5 54 83
        Card 5: 87 83 26 28 32 | 88 30 70 12 93 22 82 36
        Card 6: 31 18 13 56 72 | 74 77 10 23 35 67 36 11";
        assert_eq!(part_two(input), 30);
    }
}
