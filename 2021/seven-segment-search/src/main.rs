use std::{collections::HashMap, fs};
struct State {
    code: Vec<char>,
}

impl State {
    fn new(string: &str) -> State {
        let mut a = string.chars().collect::<Vec<char>>();
        a.sort_by(|a, b| b.cmp(a));
        State { code: a }
    }

    fn possible_numbers(&self) -> Vec<i32> {
        match self.code.len() {
            2 => vec![1],
            3 => vec![7],
            4 => vec![4],
            5 => vec![5, 2, 3],
            6 => vec![9, 6, 0],
            _ => vec![8],
        }
    }

    fn shared(&self, with: &Vec<char>) -> i32 {
        let mut shared = 0;

        for a in &self.code {
            for b in with {
                if a == b {
                    shared += 1
                }
            }
        }

        shared
    }
}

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

    fn hash_map(&self) -> HashMap<Vec<char>, i32> {
        // println!(
        //     "{:?}",
        //     self.inputs
        //         .iter()
        //         .map(|v| &v.code)
        //         .collect::<Vec<&Vec<char>>>()
        // );
        let mut letter_to_num = HashMap::new();
        let mut num_to_letter: HashMap<i32, Vec<char>> = HashMap::new();

        let mut inputs: Vec<(&State, Vec<i32>)> = self
            .inputs
            .iter()
            .map(|v| (v, v.possible_numbers()))
            .collect();

        inputs.sort_by(|a, b| a.1.len().cmp(&b.1.len()));

        inputs.iter().for_each(|(state, n)| {
            if n.len() == 1 {
                // println!("{} {:?}", n[0], state.code.clone());
                letter_to_num.insert(state.code.clone(), n[0]);
                num_to_letter.insert(n[0], state.code.clone());
            } else if n.contains(&5) {
                if state.shared(num_to_letter.get(&1).unwrap()) == 2 {
                    letter_to_num.insert(state.code.clone(), 3);
                    num_to_letter.insert(3, state.code.clone());
                } else if state.shared(num_to_letter.get(&4).unwrap()) == 3 {
                    letter_to_num.insert(state.code.clone(), 5);
                    num_to_letter.insert(5, state.code.clone());
                } else {
                    letter_to_num.insert(state.code.clone(), 2);
                    num_to_letter.insert(2, state.code.clone());
                }
            } else {
                if state.shared(num_to_letter.get(&4).unwrap()) == 4 {
                    letter_to_num.insert(state.code.clone(), 9);
                    num_to_letter.insert(9, state.code.clone());
                } else if state.shared(num_to_letter.get(&1).unwrap()) == 1 {
                    letter_to_num.insert(state.code.clone(), 6);
                    num_to_letter.insert(6, state.code.clone());
                } else {
                    letter_to_num.insert(state.code.clone(), 0);
                    num_to_letter.insert(0, state.code.clone());
                }
            }
        });

        letter_to_num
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

    let mut t = 0;

    for d in data {
        let hash = d.hash_map();

        let mut s = String::new();

        for x in &d.outputs {
            let res = hash.get(&x.code).unwrap();
            s.push_str(res.to_string().as_str());
        }

        let n: i32 = s.parse().unwrap();

        println!("{n}");

        t += n
    }

    println!("{t}")
}
