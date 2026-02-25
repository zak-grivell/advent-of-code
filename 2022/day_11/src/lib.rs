// struct Monkey {
//     items: Items,
//     operation: Operation,
//     test: Test,
//     count: i128,
// }

// impl From<&str> for Monkey {
//     fn from(s: &str) -> Self {
//         Monkey {
//             items: Items::from(s.lines().find(|v| v.contains("Starting items:")).unwrap()),
//             operation: Operation::from(s.lines().find(|v| v.contains("Operation:")).unwrap()),
//             test: Test::from(s.split_inclusive("Test:").last().unwrap()),
//             count: 0,
//         }
//     }
// }

// impl Monkey {
//     fn inpect_item_pt1(&mut self) -> Vec<(i128, i128)> {
//         let mut res = Vec::new();

//         for (_, item) in self.items.0.iter().enumerate() {
//             self.count += 1;

//             let new_level = (self.operation.calculate(*item) as f32 / 3.0).floor() as i128;

//             res.push((self.test.throw_to(new_level), new_level))
//         }

//         self.items.0 = Vec::new();

//         res
//     }

//     fn inpect_item_pt2(&mut self) -> Vec<(i128, i128)> {
//         let mut res = Vec::new();

//         for (_, item) in self.items.0.iter().enumerate() {
//             self.count += 1;

//             let new_level = self.operation.calculate(*item);

//             res.push((self.test.throw_to(new_level), new_level))
//         }

//         self.items.0 = Vec::new();

//         res
//     }
// }

// struct Items(Vec<i128>);

// impl From<&str> for Items {
//     fn from(line: &str) -> Self {
//         Items(
//             line.replace("Starting items: ", "")
//                 .replace(' ', "")
//                 .split(',')
//                 .map(|n| n.parse().unwrap())
//                 .collect(),
//         )
//     }
// }

// enum Operation {
//     Multiply((Value, Value)),
//     Add((Value, Value)),
// }

// impl Operation {
//     fn calculate(&self, old: i128) -> i128 {
//         match self {
//             Operation::Multiply((val1, val2)) => {
//                 println!("{:?} {:?} {}", val1, val2, old);
//                 val1.get(old) * val2.get(old)
//             }
//             Operation::Add((val1, val2)) => val1.get(old) + val2.get(old),
//         }
//     }
// }

// impl From<&str> for Operation {
//     fn from(line: &str) -> Self {
//         if line.contains('*') {
//             Self::Multiply((
//                 Value::Old,
//                 match line
//                     .replace("Operation: new = old * ", "")
//                     .replace(' ', "")
//                     .parse()
//                     .ok()
//                 {
//                     Some(val) => Value::Number(val),
//                     None => Value::Old,
//                 },
//             ))
//         } else {
//             Self::Add((
//                 Value::Old,
//                 match line
//                     .replace("Operation: new = old + ", "")
//                     .replace(' ', "")
//                     .parse()
//                     .ok()
//                 {
//                     Some(val) => Value::Number(val),
//                     None => Value::Old,
//                 },
//             ))
//         }
//     }
// }

// #[derive(Debug)]
// enum Value {
//     Old,
//     Number(i128),
// }

// impl Value {
//     fn get(&self, old: i128) -> i128 {
//         match self {
//             Value::Number(num) => *num,
//             Value::Old => old,
//         }
//     }
// }

// struct Test {
//     divisible: i128,
//     true_location: i128,
//     false_location: i128,
// }

// impl Test {
//     fn throw_to(&self, item: i128) -> i128 {
//         if item % self.divisible == 0 {
//             self.true_location
//         } else {
//             self.false_location
//         }
//     }
// }

// impl From<&str> for Test {
//     fn from(block: &str) -> Self {
//         let lines = block.lines().collect::<Vec<_>>();
//         Test {
//             divisible: lines[0]
//                 .replace("Test:", "")
//                 .replace("divisible by", "")
//                 .replace(' ', "")
//                 .parse()
//                 .unwrap(),
//             true_location: lines[1]
//                 .replace("If true: throw to monkey ", "")
//                 .replace(' ', "")
//                 .parse()
//                 .unwrap(),
//             false_location: lines[2]
//                 .replace("If false: throw to monkey ", "")
//                 .replace(' ', "")
//                 .parse()
//                 .unwrap(),
//         }
//     }
// }

// pub fn part_one(file: &str) -> i128 {
//     let mut monkeys = file.split("\n\n").map(Monkey::from).collect::<Vec<_>>();

//     for _ in 0..20 {
//         for monkey_index in 0..monkeys.len() {
//             let moves = monkeys[monkey_index].inpect_item_pt1();

//             for (i, val) in moves {
//                 monkeys[i as usize].items.0.push(val)
//             }
//         }
//     }

//     let mut x = monkeys
//         .iter()
//         .map(|monkey| monkey.count)
//         .collect::<Vec<_>>();

//     x.sort();

//     println!("{:?}", x);

//     x[x.len() - 2..].iter().product()
// }

// pub fn part_two(file: &str) -> i128 {
//     let mut monkeys = file.split("\n\n").map(Monkey::from).collect::<Vec<_>>();

//     for _ in 0..10000 {
//         for monkey_index in 0..monkeys.len() {
//             let moves = monkeys[monkey_index].inpect_item_pt1();

//             for (i, val) in moves {
//                 monkeys[i as usize].items.0.push(val)
//             }
//         }
//     }

//     let mut x = monkeys
//         .iter()
//         .map(|monkey| monkey.count)
//         .collect::<Vec<_>>();

//     x.sort();

//     println!("{:?}", x);

//     x[x.len() - 2..].iter().product()
// }

// #[cfg(test)]
// mod tests {
//     use super::*;

//     #[test]
//     fn part_one_test() {
//         let f = std::fs::read_to_string("example.txt").unwrap();
//         let result = part_one(&f);
//         assert_eq!(result, 10605);
//     }

//     #[test]
//     fn part_two_test() {
//         let f = std::fs::read_to_string("example.txt").unwrap();
//         let result = part_two(&f);
//         assert_eq!(result, 2713310158);
//     }
// }

#[derive(Clone)]
struct Monkey {
    items: Vec<u64>,
    operation: Operation,
    test: Test,
}

#[derive(Clone)]
enum Operation {
    Mul(Value),
    Add(Value),
}

impl Operation {
    fn apply(&self, old: u64) -> u64 {
        match &self {
            Operation::Add(val) => old + val.number(old),
            Operation::Mul(val) => old * val.number(old),
        }
    }
}

#[derive(Clone)]
enum Value {
    Old,
    Num(u64),
}

impl Value {
    fn number(&self, old: u64) -> u64 {
        match self {
            Value::Num(n) => *n,
            Value::Old => old,
        }
    }
}

#[derive(Clone)]
struct Test {
    divisible: u64,
    true_recipient: usize,
    false_recipient: usize,
}

fn parse() -> Option<Vec<Monkey>> {
    let input = std::fs::read_to_string("input.txt").ok()?;

    let mut monkeys = Vec::new();
    for block in input.split("\n\n") {
        let mut lines = block.lines().skip(1);

        let (_, items) = lines.next()?.split_once(": ")?;
        let items = items
            .split_terminator(", ")
            .filter_map(|s| s.parse().ok())
            .collect();

        let (_, operation) = lines.next()?.split_once("= old ")?;
        let (operator, operand) = operation.split_once(" ")?;
        let operand = match operand {
            "old" => Value::Old,
            _ => {
                let n = operand.parse().ok()?;
                Value::Num(n)
            }
        };

        let (_, divisible) = lines.next()?.rsplit_once(" ")?;
        let divisible = divisible.parse().ok()?;
        let (_, true_recipient) = lines.next()?.rsplit_once(" ")?;
        let true_recipient = true_recipient.parse().ok()?;
        let (_, false_recipient) = lines.next()?.rsplit_once(" ")?;
        let false_recipient = false_recipient.parse().ok()?;

        let operation = match operator {
            "+" => Operation::Add(operand),
            "*" => Operation::Mul(operand),
            _ => panic!("Inalid input"),
        };

        let test = Test {
            divisible,
            true_recipient,
            false_recipient,
        };

        let monkey = Monkey {
            items,
            operation,
            test,
        };

        monkeys.push(monkey);
    }

    Some(monkeys)
}

pub fn part_one() -> usize {
    let mut monkeys = parse().unwrap();
    let mut inspections = vec![0; monkeys.len()];

    for _ in 0..20 {
        for idx in 0..monkeys.len() {
            let items: Vec<u64> = monkeys[idx].items.drain(..).collect();
            let monkey = monkeys[idx].clone();
            for old in items {
                // inspect
                inspections[idx] += 1;
                // operation
                let new = monkey.operation.apply(old);
                // relieved
                let new = new / 3;
                // test
                let idx = if new % monkey.test.divisible == 0 {
                    monkey.test.true_recipient
                } else {
                    monkey.test.false_recipient
                };
                let receiver = &mut monkeys[idx];
                // throw
                receiver.items.push(new);
            }
        }
    }

    inspections.sort_unstable();
    inspections.iter().rev().take(2).product()
}

pub fn part_two() -> usize {
    let mut monkeys = parse().unwrap();
    let mut inspections = vec![0; monkeys.len()];
    let common_multiple: u64 = monkeys.iter().map(|monkey| monkey.test.divisible).product();

    for _ in 0..10_000 {
        for idx in 0..monkeys.len() {
            let items: Vec<u64> = monkeys[idx].items.drain(..).collect();
            let monkey = monkeys[idx].clone();
            for old in items {
                // inspect
                inspections[idx] += 1;
                // operation
                let new = monkey.operation.apply(old);
                // not relieved
                let new = new % common_multiple;
                // test
                let idx = if new % monkey.test.divisible == 0 {
                    monkey.test.true_recipient
                } else {
                    monkey.test.false_recipient
                };
                let receiver = &mut monkeys[idx];
                // throw
                receiver.items.push(new);
            }
        }
    }

    inspections.sort_unstable();
    inspections.iter().rev().take(2).product()
}
