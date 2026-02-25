use std::fs;

fn reproduce_if_ready(days_until_reproduce: i32) -> Vec<i32> {
    if days_until_reproduce != 0 {
        vec![days_until_reproduce - 1]
    } else {
        vec![6, 8]
    }
}

fn get_data(file: &str) -> Vec<i32> {
    fs::read_to_string(file)
        .unwrap()
        .split(",")
        .map(|v| v.parse().unwrap())
        .collect()
}

fn get_after_days(days: i32, fish: Vec<i32>) -> i32 {
    (0..days)
        .fold(fish, |acc: Vec<i32>, _| {
            acc.iter().fold(vec![], |acc, v| {
                [acc, reproduce_if_ready(v.clone())].concat()
            })
        })
        .iter()
        .sum()
}

fn main() {
    let data = get_data("data.txt");

    println!("{}", get_after_days(256, data))
}
