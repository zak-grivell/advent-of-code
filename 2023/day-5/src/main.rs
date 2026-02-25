use itertools::Itertools;
use std::collections::HashMap;

fn main() {
    let input = include_str!("../input.txt");

    println!("part one result {}", part_one(input));
    println!("part two result {}", part_two(input));
}

#[derive(Debug)]
struct Map {
    destination_range_start: i64,
    source_range_start: i64,
    range_length: i64,
}

impl From<&str> for Map {
    fn from(line: &str) -> Self {
        let [destination_range_start, source_range_start, range_length]: [i64; 3] = line
            .split_ascii_whitespace()
            .map(|num| num.parse::<i64>().unwrap())
            .collect::<Vec<_>>()
            .try_into()
            .unwrap_or_else(|v| panic!("wtf {:?}", v));

        Map {
            destination_range_start,
            source_range_start,
            range_length,
        }
    }
}

#[derive(Debug)]
struct MapBlock {
    maps: Vec<Map>,
}

impl From<&str> for MapBlock {
    fn from(block: &str) -> Self {
        let lines = block.lines().collect::<Vec<_>>();

        MapBlock {
            maps: lines.iter().skip(1).copied().map(Map::from).collect(),
        }
    }
}

impl MapBlock {
    fn map_seed(&self, num: i64) -> i64 {
        for map in &self.maps {
            if num >= map.source_range_start && num < map.source_range_start + map.range_length {
                return num - map.source_range_start + map.destination_range_start;
            }
        }

        num
    }
}

fn part_one(input: &str) -> i64 {
    let blocks = input.split("\n\n").collect::<Vec<_>>();

    let seeds = blocks
        .first()
        .unwrap()
        .replace("seeds: ", "")
        .split_ascii_whitespace()
        .map(|v| v.replace(' ', "").parse::<i64>().unwrap())
        .collect::<Vec<_>>();

    let maps = blocks
        .iter()
        .skip(1)
        .copied()
        .map(MapBlock::from)
        .collect::<Vec<_>>();

    let mut current_seeds = seeds;

    for block in maps {
        for seed in current_seeds.iter_mut() {
            *seed = block.map_seed(*seed);
        }
    }

    *current_seeds.iter().min().unwrap()
}

fn part_two(input: &str) -> i64 {
    let blocks = input.split("\n\n").collect::<Vec<_>>();

    let seeds = blocks
        .first()
        .unwrap()
        .replace("seeds: ", "")
        .split_ascii_whitespace()
        .map(|v| v.replace(' ', "").parse::<i64>().unwrap())
        .tuples::<(_, _)>()
        .flat_map(|(start, length)| start..=start + length)
        .collect::<Vec<_>>();

    let mut current_seeds = seeds;

    blocks
        .iter()
        .skip(1)
        .copied()
        .map(MapBlock::from)
        .for_each(|block| {
            for seed in current_seeds.iter_mut() {
                *seed = block.map_seed(*seed);
            }

            println!("block done");
        });

    *current_seeds.iter().min().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_test() {
        let input = "seeds: 79 14 55 13

seed-to-soil map:
50 98 2
52 50 48

soil-to-fertilizer map:
0 15 37
37 52 2
39 0 15

fertilizer-to-water map:
49 53 8
0 11 42
42 0 7
57 7 4

water-to-light map:
88 18 7
18 25 70

light-to-temperature map:
45 77 23
81 45 19
68 64 13

temperature-to-humidity map:
0 69 1
1 0 69

humidity-to-location map:
60 56 37
56 93 4";
        assert_eq!(part_one(input), 35);
    }

    #[test]
    fn part_two_test() {
        let input = "seeds: 79 14 55 13

seed-to-soil map:
50 98 2
52 50 48

soil-to-fertilizer map:
0 15 37
37 52 2
39 0 15

fertilizer-to-water map:
49 53 8
0 11 42
42 0 7
57 7 4

water-to-light map:
88 18 7
18 25 70

light-to-temperature map:
45 77 23
81 45 19
68 64 13

temperature-to-humidity map:
0 69 1
1 0 69

humidity-to-location map:
60 56 37
56 93 4";
        assert_eq!(part_two(input), 46);
    }
}
