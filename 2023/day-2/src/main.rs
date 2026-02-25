use core::num;

fn main() {
    let input = include_str!("../input.txt");

    println!("part one result {}", part_one(input));
    println!("part one result {}", part_two(input));
}

#[derive(Debug)]
struct Game {
    id: i32,
    sets: Vec<Set>,
}

impl From<&str> for Game {
    fn from(line: &str) -> Self {
        let split = line.split(':').collect::<Vec<_>>();

        dbg!( split[0]
            .chars()
            .filter(|c| c.is_ascii_digit())
            .collect::<String>());

        Game {
            id: split[0]
                .chars()
                .filter(|c| c.is_ascii_digit())
                .collect::<String>()
                .parse()
                .unwrap(),
            sets: split[1].split(';').map(Set::from).collect(),
        }
    }
}

#[derive(Debug)]
struct Set {
    red: Option<i32>,
    green: Option<i32>,
    blue: Option<i32>,
}

impl From<&str> for Set {
    fn from(line: &str) -> Self {
        let mut red = None;
        let mut green = None;
        let mut blue = None;

        line.split(',').for_each(|item| {
            let number = item
                .chars()
                .filter(|c| c.is_ascii_digit())
                .collect::<String>()
                .parse::<i32>()
                .unwrap();

            if item.contains("red") {
                red = Some(number)
            } else if item.contains("blue") {
                blue = Some(number)
            } else if item.contains("green") {
                green = Some(number)
            }
        });

        Set { blue, red, green }
    }
}

fn decode_data(input: &str) -> Vec<Game> {
    input
        .lines()
        .filter(|line| !line.is_empty())
        .map(Game::from)
        .collect()
}

fn part_one(input: &str) -> i32 {
    let data = decode_data(input);

    data.iter()
        .filter(|game| {
            let red_ok = game.sets.iter().filter_map(|set| set.red).max()
                .map(|max| max <= 12).unwrap_or(true);
            let blue_ok = game.sets.iter().filter_map(|set| set.blue).max()
                .map(|max| max <= 14).unwrap_or(true);
            let green_ok = game.sets.iter().filter_map(|set| set.green).max()
                .map(|max| max <= 13).unwrap_or(true);

            red_ok && blue_ok && green_ok
        })
        .map(|game| game.id)
        .sum()
}

fn part_two(input: &str) -> i32 {
    let data = decode_data(input);

    data.iter()
    .map(|game| {
        let red = game.sets.iter().filter_map(|set| set.red).max().unwrap();
        let blue = game.sets.iter().filter_map(|set| set.blue).max().unwrap();
        let green = game.sets.iter().filter_map(|set| set.green).max().unwrap();

        red * blue * green
    })
    .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_test() {
        let input = "Game 1: 3 blue, 4 red; 1 red, 2 green, 6 blue; 2 green
        Game 2: 1 blue, 2 green; 3 green, 4 blue, 1 red; 1 green, 1 blue
        Game 3: 8 green, 6 blue, 20 red; 5 blue, 4 red, 13 green; 5 green, 1 red
        Game 4: 1 green, 3 red, 6 blue; 3 green, 6 red; 3 green, 15 blue, 14 red
        Game 5: 6 red, 1 blue, 3 green; 2 blue, 1 red, 2 green";
        assert_eq!(part_one(input), 8);
    }

    #[test]
    fn part_two_test() {
        let input = "Game 1: 3 blue, 4 red; 1 red, 2 green, 6 blue; 2 green
        Game 2: 1 blue, 2 green; 3 green, 4 blue, 1 red; 1 green, 1 blue
        Game 3: 8 green, 6 blue, 20 red; 5 blue, 4 red, 13 green; 5 green, 1 red
        Game 4: 1 green, 3 red, 6 blue; 3 green, 6 red; 3 green, 15 blue, 14 red
        Game 5: 6 red, 1 blue, 3 green; 2 blue, 1 red, 2 green";
        assert_eq!(part_two(input), 2286);
    }
}
