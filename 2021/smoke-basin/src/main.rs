use std::{collections::HashMap, fs, hash::Hash};

type Map = HashMap<Point, i32>;

#[derive(Eq, PartialEq, Hash, Clone, Copy, Debug)]
struct Point {
    x: i32,
    y: i32,
}
struct HeightMap(Map);

impl HeightMap {
    fn from_file(path: &str) -> HeightMap {
        let mut map = HashMap::new();

        for (y, row) in fs::read_to_string(path).unwrap().lines().enumerate() {
            for (x, v) in row.chars().enumerate() {
                let point = Point {
                    x: x as i32,
                    y: y as i32,
                };

                map.insert(point, v.to_digit(10).unwrap() as i32);
            }
        }

        HeightMap(map)
    }

    fn point(&self, x: i32, y: i32) -> Option<(Point, i32)> {
        let point = Point { x, y };

        self.0.get(&point).map(|value| (point, *value))
    }

    fn areas_around(&self, Point { x, y }: &Point) -> Vec<(Point, i32)> {
        [
            self.point(*x + 1, *y),
            self.point(*x - 1, *y),
            self.point(*x, *y + 1),
            self.point(*x, *y - 1),
        ]
        .iter()
        .cloned()
        .flatten()
        .collect()
    }

    fn get_low_areas(&self) -> Map {
        let mut map = HashMap::new();

        for (point, area) in self.0.iter() {
            let areas_around = self.areas_around(point);

            if areas_around.iter().all(|v| v.1 > *area) {
                map.insert(*point, *area);
            }
        }

        map
    }

    fn get_total_risk(&self) -> i32 {
        let low_areas = self.get_low_areas();

        low_areas.iter().map(|(_, value)| value + 1).sum()
    }

    fn get_basins(&self) -> Vec<Map> {
        let mut basins = vec![];
        let low_areas = self.get_low_areas();

        for (low_point, low_value) in low_areas {
            let mut map = HashMap::new();
            map.insert(low_point, low_value);

            for _ in low_value..=9 {
                for (p, _) in map.clone().iter() {
                    let areas = self.areas_around(p);

                    for (point, value) in areas {
                        if value != 9 {
                            map.insert(point, value);
                        }
                    }
                }
            }

            basins.push(map);
        }

        basins
    }

    fn get_basin_product(&self) -> i32 {
        let basins = self.get_basins();
        let mut sums = vec![];

        for basin in basins {
            // for x in &basin {
            //     println!("({},{}) : {}", x.0.x, x.0.y, x.1)
            // }
            // println!("size: {}\n\n", basin.len());
            sums.push(basin.len())
        }

        sums.sort_unstable();
        sums.reverse();

        (sums[0] * sums[1] * sums[2]) as i32
    }
}

fn main() {
    let data = HeightMap::from_file("data.txt");
    let risk = data.get_total_risk();
    let basin_product = data.get_basin_product();

    println!("risk: {risk}");

    println!("basins {basin_product}");
}
