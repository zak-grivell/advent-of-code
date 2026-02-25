use std::fs;

enum Move {
    Up(i32),
    Down(i32),
    Forward(i32),
}

struct Position {
    depth: i32,
    horizontal: i32,
    aim: i32,
}

fn main() {
    let data = get_data();
    let mut position = Position {
        depth: 0,
        horizontal: 0,
        aim: 0,
    };

    data.iter().for_each(|v| match v {
        Move::Down(v) => position.aim += v,
        Move::Up(v) => position.aim -= v,
        Move::Forward(v) => {
            position.horizontal += v;
            position.depth += v * position.aim;
        }
    });

    println!(
        "horizontal position: {:?}, depth: {:?}",
        position.horizontal, position.depth
    );
    println!("answer:{}", position.depth * position.horizontal)
}

fn get_data() -> Vec<Move> {
    fs::read_to_string("data.txt")
        .unwrap()
        .lines()
        .map(|line| {
            let words: Vec<&str> = line.split_whitespace().collect();
            return match words[0] {
                "up" => Move::Up(words[1].parse::<i32>().unwrap()),
                "down" => Move::Down(words[1].parse::<i32>().unwrap()),
                "forward" => Move::Forward(words[1].parse::<i32>().unwrap()),
                _ => panic!("unknown command"),
            };
        })
        .collect()
}
