pub fn part_one(file: &str) -> i32 {
    file.lines()
        .map(|line| {
            (
                Move::from(line.chars().next().unwrap()),
                Move::from(line.chars().last().unwrap()),
            )
        })
        .map(|(oppenent, player)| player.points() + player.compare(oppenent).score())
        .sum()
}

pub fn part_two(file: &str) -> i32 {
    file.lines()
        .map(|line| {
            (
                Move::from(line.chars().next().unwrap()),
                MoveResult::from(line.chars().last().unwrap()),
            )
        })
        .map(|(other, result)| (other, result.get_player_move(other)))
        .map(|(oppenent, player)| player.points() + player.compare(oppenent).score())
        .sum()
}

#[derive(Debug)]
enum MoveResult {
    Loose,
    Win,
    Draw,
}

impl MoveResult {
    fn score(&self) -> i32 {
        match self {
            MoveResult::Draw => 3,
            MoveResult::Loose => 0,
            MoveResult::Win => 6,
        }
    }

    fn get_player_move(&self, other: Move) -> Move {
        match self {
            Self::Draw => other,
            Self::Win => other.loose_to(),
            Self::Loose => other.win_against(),
        }
    }
}

impl From<char> for MoveResult {
    fn from(character: char) -> Self {
        match character {
            'X' => Self::Loose,
            'Y' => Self::Draw,
            'Z' => Self::Win,
            _ => panic!("AUUU"),
        }
    }
}

#[derive(PartialEq, Eq, Debug, Clone, Copy)]
enum Move {
    Rock,
    Paper,
    Scissors,
}

impl From<char> for Move {
    fn from(character: char) -> Self {
        match character {
            'A' | 'X' => Self::Rock,
            'B' | 'Y' => Self::Paper,
            'C' | 'Z' => Self::Scissors,
            _ => panic!("AUUU"),
        }
    }
}

impl Move {
    fn points(&self) -> i32 {
        use Move::*;
        match self {
            Rock => 1,
            Paper => 2,
            Scissors => 3,
        }
    }

    fn compare(&self, other: Move) -> MoveResult {
        if self == &other {
            MoveResult::Draw
        } else if self.win_against() == other {
            MoveResult::Win
        } else {
            MoveResult::Loose
        }
    }

    fn win_against(&self) -> Move {
        match self {
            Move::Paper => Move::Rock,
            Move::Rock => Move::Scissors,
            Move::Scissors => Move::Paper,
        }
    }

    fn loose_to(&self) -> Move {
        match self {
            Move::Paper => Move::Scissors,
            Move::Rock => Move::Paper,
            Move::Scissors => Move::Rock,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_test() {
        let f = std::fs::read_to_string("example.txt").unwrap();
        let result = part_one(&f);
        assert_eq!(result, 15);
    }

    #[test]
    fn part_two_test() {
        let f = std::fs::read_to_string("example.txt").unwrap();
        let result = part_two(&f);
        assert_eq!(result, 12);
    }
}
