use std::{collections::HashMap, fs};

struct Display {
    inputs: Vec<State>,
    outputs: Vec<State>,
}

impl Display {
    fn new(v: &str) -> Display {
        let split = v.split("|").collect::<Vec<&str>>();

        Display {
            inputs: { split[0].split_whitespace().map(|v| State::new(v)).collect() },
            outputs: { split[1].split_whitespace().map(|v| State::new(v)).collect() },
        }
    }

    fn get_map(&self) -> HashMap<usize, usize> {
        let mut hash = HashMap::new();

        self.inputs.iter().for_each(|v| {
            if v.to_number() == 0 {
                hash.insert(
                    6,
                    v.as_array
                        .iter()
                        .enumerate()
                        .reduce(|acc, v| if *v.1 == false { v } else { acc })
                        .unwrap()
                        .0,
                )
                .unwrap();
            }
        });

        hash
    }
}

struct State {
    string: String,
    as_array: Vec<bool>,
    len: usize,
}

impl State {
    fn new(input: &str) -> State {
        let x: Vec<bool> = ['a', 'b', 'c', 'd', 'e', 'f', 'g']
            .iter()
            .map(|v| input.contains(*v))
            .collect();

        State {
            string: input.to_string(),
            len: x.iter().map(|v| if *v { 1 } else { 0 }).sum(),
            as_array: x,
        }
    }

    fn to_number(&self) -> i32 {
        if self.len == 2 {
            1
        } else if self.len == 3 {
            7
        } else if self.len == 4 {
            4
        } else if self.len == 7 {
            8
        } else {
            0
        }
    }
}

fn get_data(file_name: &str) -> Vec<Display> {
    fs::read_to_string(file_name)
        .unwrap()
        .lines()
        .map(|line| Display::new(line))
        .collect()
}

fn main() {
    let data = get_data("data.txt");

    let x = data
        .iter()
        .map(|v| {
            v.outputs
                .iter()
                .map(|e| if e.to_number() == 0 { 0 } else { 1 })
                .sum::<i32>()
        })
        .sum::<i32>();
    println!("{x}");
}
