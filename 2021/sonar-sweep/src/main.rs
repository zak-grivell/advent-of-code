mod get_data;

fn main() {
    let data = get_data::get_data();
    let one_figure = one_figure_summary(&data);
    println!(
        "there are {} measurements that are greater than the previous",
        one_figure
    );
    let three_figure = three_figure_summary(&data);
    println!(
        "there are {} 3 figure measurements that are greater than the previous",
        three_figure
    );
}

fn one_figure_summary(data: &Vec<i32>) -> i32 {
    data.iter().enumerate().fold(0, |acc, (i, v)| {
        if i == 0 {
            return acc;
        }

        if data[i - 1] < *v {
            return acc + 1;
        }

        return acc;
    })
}

fn three_figure_summary(data: &Vec<i32>) -> i32 {
    let figures = data
        .iter()
        .enumerate()
        .fold(vec![], |acc, (i, _)| -> Vec<i32> {
            if i < data.len() - 2 {
                return [acc, vec![data[i] + data[i + 1] + data[i + 2]]].concat();
            }
            return acc;
        });

    figures.iter().enumerate().fold(0, |acc, (i, v)| {
        if i == 0 {
            return acc;
        }

        if figures[i - 1] < *v {
            return acc + 1;
        }

        return acc;
    })
}
