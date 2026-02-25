use std::{fs, usize};

#[derive(Clone)]
struct HeightMap {
    areas: Vec<Vec<Area>>,
}

fn points_display(areas: &Vec<Area>) {
    for area in areas {
        println!("x: {}, y: {} value: {}", area.x, area.y, area.value)
    }
}

impl HeightMap {
    fn from_file(path: &str) -> HeightMap {
        HeightMap {
            areas: fs::read_to_string(path)
                .unwrap()
                .lines()
                .enumerate()
                .map(|(y, line)| {
                    line.chars()
                        .enumerate()
                        .map(|(x, value)| Area::from(value, x, y))
                        .collect::<Vec<Area>>()
                })
                .collect(),
        }
    }
    fn get_point(&self, x: i32, y: i32) -> Option<&Area> {
        let point: (Result<usize, _>, Result<usize, _>) = (x.try_into(), y.try_into());

        if let (Ok(x), Ok(y)) = point {
            self.areas.get(y)?.get(x)
        } else {
            None
        }
    }

    fn get_low_areas(&self) -> Vec<&Area> {
        self.areas
            .iter()
            .map(|row| {
                row.iter()
                    .filter(|area| {
                        !area
                            .areas_around(self)
                            .iter()
                            .map(|other_area| other_area.value <= area.value)
                            .any(|v| v)
                    })
                    .collect::<Vec<&Area>>()
            })
            .collect::<Vec<Vec<&Area>>>()
            .concat()
    }

    fn get_total_risk(&self) -> i32 {
        let low_areas = self.get_low_areas();

        low_areas.iter().map(|n| n.value + 1).sum()
    }

    fn get_basins(&self) -> Vec<Vec<Area>> {
        let low_areas = vec![self.get_low_areas()[0]];

        let mut x = low_areas
            .iter()
            .map(|low_area| {
                (low_area.value..=9).fold(vec![**low_area], |acc, _| {
                    let y = acc
                        .iter()
                        .flat_map(|area| {
                            area.areas_around(self)
                                .into_iter()
                                .filter(|area_2| area_2.value != 9)
                                .collect::<Vec<Area>>()
                        })
                        // .inspect(|v| println!("{v:?}"))
                        .filter(|v| {
                            !(acc
                                .iter()
                                .inspect(|a| {
                                    println!(
                                        "{} ax{} ay{} vx{} vy{}",
                                        a.x == v.x && a.y == v.y,
                                        a.x,
                                        a.y,
                                        v.x,
                                        v.y
                                    )
                                })
                                .all(|a| a.x == v.x && a.y == v.y))
                        })
                        .collect();

                    println!("next");

                    [acc, y].concat()
                })
            })
            .collect::<Vec<Vec<Area>>>();

        // points_display(&x[0]);
        println!("{}", x[0].len());

        x.sort_by(|a, b| a.len().partial_cmp(&b.len()).unwrap());

        x
    }
}

#[derive(Clone, PartialEq, Copy, Debug)]
struct Area {
    value: i32,
    x: i32,
    y: i32,
}

impl Area {
    fn from(value: char, x: usize, y: usize) -> Area {
        Area {
            value: value.to_digit(10).unwrap() as i32,
            x: x as i32,
            y: y as i32,
        }
    }

    fn areas_around(self, height_map: &HeightMap) -> Vec<Area> {
        vec![
            height_map.get_point(self.x + 1, self.y),
            height_map.get_point(self.x - 1, self.y),
            height_map.get_point(self.x, self.y + 1),
            height_map.get_point(self.x, self.y - 1),
        ]
        .iter()
        .filter_map(|v| *v)
        .copied()
        .collect()
    }
}
fn main() {
    let height_map = HeightMap::from_file("example.txt");
    let basins = height_map.get_basins();
    let risk = height_map.get_total_risk();

    println!("risk: {risk}");
    println!(
        "basins: {}",
        basins[0].len() * basins[1].len() * basins[2].len()
    );
}

// fn main() {
//     let a = ["1", "two", "NaN", "four", "5"];

//     let mut iter: Vec<i32> = a
//         .iter()
//         .filter_map(|s| {
//             //hello
//             let x = s.parse().ok();
//             x
//         })
//         .collect();
// }

// fn get_safe(data: &Vec<Vec<i32>>, x: i32, y: i32) -> i32 {
//     data.get(y + 1)
//         .unwrap_or(&vec![] as &Vec<i32>)
//         .get(x)
//         .unwrap_or(&9)
//         .clone()
// }

// fn get_risk_levels(data: Vec<Vec<i32>>) -> Vec<i32> {
//     let mut tot = vec![];
//     for (y, row) in data.iter().enumerate() {
//         for (x, val) in row.iter().enumerate() {
//             let x: i32 = x;
//             let y: i32 = y;

//             if val == &0
//                 || get_safe(&data, x, y + 1) > *val
//                     && get_safe(&data, x, y - 1) > *val
//                     && get_safe(&data, x + 1, y) > *val
//                     && get_safe(&data, x - 1, y) > *val
//             {
//                 println!("{}", val);
//                 tot.push(val + 1)
//             }
//         }
//     }

//     tot
// }

// #[cfg(test)]
// mod tests {
//     use crate::{get_data, get_risk_levels};

//     #[test]
//     fn part_one() {
//         let data = get_data("example.txt");
//         let risk_levels = get_risk_levels(data);
//         println!("{risk_levels:?}");
//         assert_eq!(risk_levels.iter().sum::<i32>(), 15);
//     }
// }
