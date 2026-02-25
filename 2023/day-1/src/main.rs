fn main() {
    let input = include_str!("../input.txt");

    println!("part one result {}", part_one(input));
    println!("part two result {}", part_two(input));
}

fn part_one(input: &str) -> i32 {
    input
        .lines()
        .map(|line| {  // filer out all the non numeric characters
            line.chars()
                .filter(|char| char.is_numeric())
                .collect::<Vec<_>>()
        })
        .map(|number_list| { // join the first and last number and parse it to i32
            [
                number_list.first().unwrap().to_string(),
                number_list.last().unwrap().to_string(),
            ]
            .join("")
        })
        .map(|list| list.parse::<i32>().unwrap()) // parse the string to i32
        .sum() // sum all the numbers
}

fn part_two(input: &str) -> i32 {
    input.lines()
    .filter(|v| !v.is_empty())
    .map(|line| {
        let mut results = Vec::new();

        for (i, c) in line.chars().enumerate() {
            if c.is_ascii_digit() {
                results.push(c);
            }

            if let Some(num) = line.get(i..i+3) {
               if num == "one" {
                    results.push('1');
               } else if num == "two" {
                    results.push('2')
               } else if num == "six" {
                    results.push('6');
               }
            }

            if let Some(num) = line.get(i..i+4) {
                if num == "four" {
                    results.push('4');
               } else if num == "five" {
                    results.push('5')
               } else if num == "nine" {
                    results.push('9');
               }
            }

            if let Some(num) = line.get(i..i+5) {
                if num == "three" {
                    results.push('3');
               } else if num == "seven" {
                    results.push('7')
               } else if num == "eight" {
                    results.push('8');
               }
            }
        }

        [results.first().unwrap().to_string(), results.last().unwrap().to_string()].join("").parse::<i32>().unwrap()
    })
    .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_test() {
        let input = "1abc2
pqr3stu8vwx
a1b2c3d4e5f
treb7uchet";
        assert_eq!(part_one(input), 142);
    }

    #[test]
    fn part_two_test() {
        let input = "two1nine
eightwothree
abcone2threexyz
xtwone3four
4nineeightseven2
zoneight234
7pqrstsixteen";
        assert_eq!(part_two(input), 281);
    }
}
