use std::fs;

pub fn get_data() -> Vec<i32> {
    fs::read_to_string("text.txt")
        .expect("Something went wrong reading the file")
        .lines()
        .map(|v| -> i32 { v.parse::<i32>().unwrap() })
        .collect()
}
