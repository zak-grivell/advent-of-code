use day_9::part_two;

fn main() {
    let f = std::fs::read_to_string("examplept2.txt").unwrap();
    println!("Part Two: {:?}", part_two(&f))
}
