#![feature(iter_array_chunks)]

pub fn part_one(file: &str) -> String {
    let [start, end]: [&str; 2] = file
        .split("\n\n")
        .collect::<Vec<&str>>()
        .try_into()
        .unwrap();

    let mut pos = parse_start(start);

    end.lines()
        .map(|line| {
            line.replace("move", "")
                .replace("from", "")
                .replace("to", "")
                .split_whitespace()
                .map(|v| v.parse::<i32>().unwrap())
                .collect::<Vec<_>>()
        })
        .for_each(|insructions| {
            let num_to_move = insructions[0];
            let from = insructions[1] as usize - 1;
            let to = insructions[2] as usize - 1;

            (0..num_to_move).for_each(|_| {
                let moving = pos[from].pop().unwrap();
                pos[to].push(moving);
            });
        });

    pos.iter().filter_map(|v| v.last()).collect::<String>()
}

fn parse_start(start: &str) -> Vec<Vec<char>> {
    let mut stacks: Vec<Vec<char>> = vec![
        vec![],
        vec![],
        vec![],
        vec![],
        vec![],
        vec![],
        vec![],
        vec![],
        vec![],
    ];

    start
        .lines()
        .filter(|line| !line.contains("1"))
        .for_each(|line| {
            line.chars()
                .array_chunks::<4>()
                .map(|v| {
                    v.iter()
                        .cloned()
                        .filter(|c| c != &' ' && c != &'[' && c != &']')
                        .last()
                        .unwrap_or(' ')
                })
                .enumerate()
                .for_each(|(i, c)| {
                    if c != ' ' {
                        if let Some(col) = stacks.get_mut(i) {
                            col.push(c);
                        } else {
                            stacks.insert(i, vec![c])
                        }
                    }
                });
        });

    for column in stacks.iter_mut() {
        column.reverse()
    }
    stacks
}

pub fn part_two(file: &str) -> String {
    let [start_data, instrutions]: [&str; 2] = file
        .split("\n\n")
        .collect::<Vec<&str>>()
        .try_into()
        .unwrap();

    let mut stacks = parse_start(start_data);

    instrutions
        .lines()
        .map(|line| {
            line.replace("move", "")
                .replace("from", "")
                .replace("to", "")
                .split_whitespace()
                .map(|v| v.parse::<usize>().unwrap())
                .collect::<Vec<_>>()
        })
        .for_each(|insructions| {
            let num_to_move = insructions[0];
            let from = insructions[1] - 1;
            let to = insructions[2] - 1;

            let len = stacks[from].len();

            let v: Vec<_> = stacks[from].drain(len - num_to_move..len).collect();

            let mut b = v.clone();

            stacks[to].append(&mut b);
        });

    stacks.iter().filter_map(|v| v.last()).collect::<String>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_test() {
        let f = std::fs::read_to_string("example.txt").unwrap();
        let result = part_one(&f);
        assert_eq!(result, "CMZ");
    }

    #[test]
    fn part_two_test() {
        let f = std::fs::read_to_string("example.txt").unwrap();
        let result = part_two(&f);
        assert_eq!(result, "MCD");
    }
}
