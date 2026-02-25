use template::part_two;

fn main() {
    let f = std::fs::read_to_string("input.txt").unwrap();
    println!("Part Two: {:?}", part_two(&f))
}
