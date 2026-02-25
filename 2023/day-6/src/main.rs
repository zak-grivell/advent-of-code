use std::iter::zip;

fn main() {
    let input = include_str!("../input.txt");

    println!("part one result {}", part_one(input));
    println!("part two result {}", part_two(input));
}

fn calculate_equal_times(time_given: f32, best_distance: f32) -> (f32, f32) {
    // let a = -1
    // let b = time_given;
    // let c = -best_distance;

    (
        (-time_given + (time_given.powi(2) - 4_f32 * -1_f32 * -best_distance).sqrt())
            / -2_f32,
        (-time_given - (time_given.powi(2) - 4_f32 * -1_f32 * -best_distance).sqrt())
            / -2_f32,
    )
}

fn part_one(input: &str) -> i32 {
    let lines = input.lines().collect::<Vec<_>>();

    let times = lines[0]
        .replace("Time:", "")
        .split_ascii_whitespace()
        .filter_map(|n| n.parse::<f32>().ok())
        .collect::<Vec<_>>();
    let distances = lines[1]
        .replace("Distance:", "")
        .split_ascii_whitespace()
        .filter_map(|n| n.parse::<f32>().ok())
        .collect::<Vec<_>>();

    zip(times, distances)
        .map(|(l, s)| calculate_equal_times(l, s))
        .map(|(r1, r2)| r2.ceil() - r1.floor())
        .map(|d| d as i32 - 1)
        .product::<i32>()
}

fn part_two(input: &str) -> i32 {
    let lines = input.lines().collect::<Vec<_>>();

    let times = lines[0]
        .replace("Time:", "")
        .replace(' ', "")
        .parse::<f32>()
        .unwrap();


    let distances = lines[1]
        .replace("Distance:", "")
        .replace(' ', "")
        .parse::<f32>()
        .unwrap();

        let (r1, r2) = calculate_equal_times(times, distances);

        let diff = r2.ceil() - r1.floor() - 1_f32;

        diff as i32 
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_test() {
        let input = "Time:      7  15   30
        Distance:  9  40  200
        ";
        assert_eq!(part_one(input), 288);
    }

    #[test]
    fn part_two_test() {
        let input = "Time:      7  15   30
        Distance:  9  40  200
        ";
        assert_eq!(part_two(input), 71503);
    }
}
