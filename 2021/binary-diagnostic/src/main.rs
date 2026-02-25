use std::fs;

type Data = Vec<Row>;
type Row = [bool; 12];

fn main() {
    let data = get_data();

    println!("power consumption: {}", get_power_consumption(&data));
    println!("life support rating: {}", get_life_support_rating(&data));
}

fn get_power_consumption(data: &Data) -> i32 {
    let bins = (0..12)
        .map(|i| {
            let t = data.iter().map(|v| v[i]).fold((0, 0), |acc, v| {
                if v {
                    (acc.0, acc.1 + 1)
                } else {
                    (acc.0 + 1, acc.1)
                }
            });
            if t.0 > t.1 {
                ('0', '1')
            } else {
                ('1', '0')
            }
        })
        .fold((String::from(""), String::from("")), |acc, v| {
            (acc.0 + &v.0.to_string(), acc.1 + &v.1.to_string())
        });

    bin_to_num(bins.0) * bin_to_num(bins.1)
}

fn get_life_support_rating(data: &Data) -> i32 {
    let v = (0..12).fold((data.clone(), data.clone()), |acc, i| {
        (
            {
                if acc.0.len() == 1 {
                    acc.0
                } else {
                    let bits: Vec<bool> = acc.0.iter().map(|x| x[i]).collect();
                    let count = bits
                        .iter()
                        .fold(0, |acc, v| if *v == true { acc + 1 } else { acc });
                    let h: f32 = bits.len() as f32 / 2 as f32;
                    let c: f32 = count as f32;
                    let popular = c >= h;

                    println!("count: {} popular:{} total:{}", count, popular, acc.0.len());

                    let e: Data = acc
                        .0
                        .iter()
                        .filter(|x| x[i] == popular)
                        .map(|x| *x)
                        .collect();

                    e
                }
            },
            {
                if acc.1.len() == 1 {
                    acc.1
                } else {
                    let bits: Vec<bool> = acc.1.iter().map(|x| x[i]).collect();
                    let count = bits
                        .iter()
                        .fold(0, |acc, v| if *v == true { acc + 1 } else { acc });
                    let h: f32 = bits.len() as f32 / 2 as f32;
                    let c: f32 = count as f32;
                    let popular = c < h;

                    println!("count: {} popular:{} total:{}", count, popular, acc.1.len());

                    let e: Data = acc
                        .1
                        .iter()
                        .filter(|x| x[i] == popular)
                        .map(|x| *x)
                        .collect();

                    e
                }
            },
        )
    });

    let o = arr_to_num(v.0[0]);
    let t = arr_to_num(v.1[0]);

    println!("val:{} len: {}", o, v.0[0].len());
    println!("val:{} len: {}", t, v.1[0].len());
    o * t
}

fn get_data() -> Data {
    fs::read_to_string("data.txt")
        .unwrap()
        .lines()
        .map(|v| {
            let vals: Vec<bool> = v
                .chars()
                .map(|c| if c == '1' { true } else { false })
                .collect();
            vals.try_into().unwrap()
        })
        .collect()
}

fn bin_to_num(bin: String) -> i32 {
    i32::from_str_radix(bin.as_str(), 2).unwrap()
}

fn arr_to_num(arr: Row) -> i32 {
    i32::from_str_radix(
        arr.iter()
            .map(|v| if *v { '1' } else { '0' })
            .collect::<String>()
            .as_str(),
        2,
    )
    .unwrap()
}
