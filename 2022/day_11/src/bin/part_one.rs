use day_11::part_one;

fn main() {
    let f = std::fs::read_to_string("input.txt").unwrap();
    println!("Part One: {:?}", part_one())
}
