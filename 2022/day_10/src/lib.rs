pub fn part_one(file: &str) -> i32 {
    let stop_points = vec![20, 60, 100, 140, 180, 220];

    file.lines()
        .map(Action::from)
        .flat_map(|action| action.to_simplified())
        .enumerate()
        .map(|(i, v)| (i + 1, v))
        .scan(1, |sum, (cycle, action)| {
            let r = if stop_points.contains(&cycle) {
                Some(cycle as i32 * *sum)
            } else {
                Some(0)
            };

            if let Action::Addx(val) = action {
                *sum += val
            }

            r
        })
        .sum()
}

#[derive(Debug)]
enum Action {
    Noop,
    Addx(i32),
}

impl From<&str> for Action {
    fn from(line: &str) -> Self {
        if line.contains("noop") {
            Self::Noop
        } else {
            Self::Addx(line.split_whitespace().last().unwrap().parse().unwrap())
        }
    }
}

impl Action {
    fn to_simplified(&self) -> Vec<Action> {
        match self {
            Self::Noop => vec![Self::Noop],
            Self::Addx(v) => vec![Self::Noop, Self::Addx(*v)],
        }
    }
}

pub fn part_two(file: &str) -> String {
    file.lines()
        .map(Action::from)
        .flat_map(|action| action.to_simplified())
        .enumerate()
        .map(|(i, v)| ((i as i32 % 40), v))
        .scan(1, |pos, (frame, action)| {
            let r = *pos;
            if let Action::Addx(val) = action {
                *pos += val
            }

            Some((frame, r))
        })
        .map(|(i, p)| p - i < 2 && p - i > -2)
        .map(|v| if v { "#" } else { "." })
        .collect::<String>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_test() {
        let f = std::fs::read_to_string("example.txt").unwrap();
        let result = part_one(&f);
        assert_eq!(result, 13140);
    }

    #[test]
    fn part_two_test() {
        let f = std::fs::read_to_string("example.txt").unwrap();
        let result = part_two(&f);
        assert_eq!(
            result,
            "##..##..##..##..##..##..##..##..##..##..###...###...###...###...###...###...###.####....####....####....####....####....#####.....#####.....#####.....#####.....######......######......######......###########.......#######.......#######....."
        );
    }
}
