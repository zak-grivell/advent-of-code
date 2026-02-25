use std::fs;

struct Crab {
    horizontal_position: i32,
}

impl Crab {
    fn new(horizontal_position: &str) -> Crab {
        let horizontal_position = horizontal_position.parse().unwrap();
        Crab {
            horizontal_position,
        }
    }

    fn fuel_to_get_to(&self, horizontal_position: i32) -> i32 {
        (0..=(self.horizontal_position - horizontal_position).abs()).sum()
    }
}

fn get_data(file_name: &str) -> Vec<Crab> {
    fs::read_to_string(file_name)
        .unwrap()
        .split(',')
        .map(|val| Crab::new(val))
        .collect()
}

fn get_least_fuel_to_alignment(data: Vec<Crab>) -> i32 {
    (0..500)
        .map(|i| {
            data.iter()
                .fold(0, |acc, crab| acc + crab.fuel_to_get_to(i))
        })
        .reduce(|acc, val| if acc < val { acc } else { val })
        .unwrap()
}

fn main() {
    let data = get_data("data.txt");
    let minium_fuel = get_least_fuel_to_alignment(data);
    println!("{minium_fuel:?}")
}
