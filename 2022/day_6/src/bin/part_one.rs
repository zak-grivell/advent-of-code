use template::part_one;

fn main() {
    let f = std::fs::read_to_string("input.txt").unwrap();
    println!("Part One: {:?}", part_one(&f))
}
