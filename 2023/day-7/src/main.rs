use std::cmp::Ordering;

use itertools::Itertools;

fn main() {
    let input = include_str!("../input.txt");

    println!("part one result {}", part_one(input));
    println!("part two result {}", part_two(input));
}

#[derive(PartialEq, Eq, Debug)]
struct Hand {
    bid: i32,
    cards: Cards,
}

impl Ord for Hand {
    fn cmp(&self, other: &Self) -> Ordering {
        self.cards.cmp(&other.cards)
    }
}

impl PartialOrd for Hand {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl From<&str> for Hand {
    fn from(value: &str) -> Self {
        let (cards, bid) = value.split_ascii_whitespace().collect_tuple().unwrap();

        Hand {
            bid: bid.parse::<i32>().unwrap(),
            cards: Cards::from(cards),
        }
    }
}

#[derive(PartialEq, Eq, Debug)]
struct Cards(Vec<Card>);

impl Ord for Cards {
    fn cmp(&self, other: &Self) -> Ordering {
        let self_type = CardsType::from(self);
        let other_type = CardsType::from(other);
        match self_type.cmp(&other_type) {
            Ordering::Greater => Ordering::Greater,
            Ordering::Less => Ordering::Less,
            Ordering::Equal => self
                .0
                .iter()
                .zip(other.0.iter())
                .fold_while(Ordering::Equal, |_, (card1, card2)| {
                    match card1.cmp(card2) {
                        Ordering::Equal => itertools::FoldWhile::Continue(Ordering::Equal),
                        Ordering::Less => itertools::FoldWhile::Done(Ordering::Less),
                        Ordering::Greater => itertools::FoldWhile::Done(Ordering::Greater),
                    }
                })
                .into_inner(),
        }
    }
}

impl PartialOrd for Cards {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl From<&str> for Cards {
    fn from(value: &str) -> Self {
        Cards(value.chars().map(Card::from).collect())
    }
}

impl Cards {
    fn get_counts(&self) -> Vec<(usize, Card)> {
        self.0.clone().into_iter().sorted().dedup_with_count().collect()
    }
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
enum Card {
    A,
    K,
    Q,
    J,
    T,
    N9,
    N8,
    N7,
    N6,
    N5,
    N4,
    N3,
    N2,
}

impl From<char> for Card {
    fn from(value: char) -> Self {
        match value {
            'A' => Self::A,
            'K' => Self::K,
            'Q' => Self::Q,
            'J' => Self::J,
            'T' => Self::T,
            '9' => Self::N9,
            '8' => Self::N8,
            '7' => Self::N7,
            '6' => Self::N6,
            '5' => Self::N5,
            '4' => Self::N4,
            '3' => Self::N3,
            '2' => Self::N2,
            _ => panic!("WTF"),
        }
    }
}

impl Card {
    fn strength(&self) -> u32 {
        match self {
            Card::A => 12,
            Card::K => 11,
            Card::Q => 10,
            Card::J => 9,
            Card::T => 8,
            Card::N9 => 7,
            Card::N8 => 6,
            Card::N7 => 5,
            Card::N6 => 4,
            Card::N5 => 3,
            Card::N4 => 2,
            Card::N3 => 1,
            Card::N2 => 0,
        }
    }
}

impl Ord for Card {
    fn cmp(&self, other: &Self) -> Ordering {
        self.strength().cmp(&other.strength())
    }
}

impl PartialOrd for Card {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(PartialEq, Eq, Debug)]
enum CardsType {
    FiveOfAKind(Card),
    FourOfAKind(Card),
    FullHouse(Card, Card),
    ThreeOfAKind(Card),
    TwoPair(Card, Card),
    OnePair(Card),
    HighCard(Card),
}

impl CardsType {
    fn strength(&self) -> u32 {
        match self {
            CardsType::FiveOfAKind(_) => 6,
            CardsType::FourOfAKind(_) => 5,
            CardsType::FullHouse(_, _) => 4,
            CardsType::ThreeOfAKind(_) => 3,
            CardsType::TwoPair(_, _) => 2,
            CardsType::OnePair(_) => 1,
            CardsType::HighCard(_) => 0,
        }
    }
}

impl Ord for CardsType {
    fn cmp(&self, other: &Self) -> Ordering {
        self.strength().cmp(&other.strength())
    }
}

impl PartialOrd for CardsType {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl From<&Cards> for CardsType {
    fn from(value: &Cards) -> Self {
        let counts = value.get_counts();

        if let Some((_, card)) = counts
            .iter()
            .filter(|(count, _)| *count == 5)
            .max_by(|(_, card_one), (_, card_two)| card_one.cmp(card_two))
        {
            CardsType::FiveOfAKind(*card)
        } else if let Some((_, card)) = counts
            .iter()
            .filter(|(count, _)| *count == 5)
            .max_by(|(_, card_one), (_, card_two)| card_one.cmp(card_two))
        {
            CardsType::FourOfAKind(*card)
        } else if let Some((_, three_card)) = counts
            .iter()
            .filter(|(count, _)| *count == 3)
            .max_by(|(_, card_one), (_, card_two)| card_one.cmp(card_two))
        {
            if let Some((_, two_card)) = counts
                .iter()
                .filter(|(count, _)| *count == 2)
                .max_by(|(_, card_one), (_, card_two)| card_one.cmp(card_two))
            {
                CardsType::FullHouse(*three_card, *two_card)
            } else {
                CardsType::ThreeOfAKind(*three_card)
            }
        } else if counts.iter().filter(|(count, _)| *count == 2).count() == 2 {
            CardsType::TwoPair(
                counts
                    .iter()
                    .filter(|(count, _)| *count == 2)
                    .max_by(|(_, card_one), (_, card_two)| card_one.cmp(card_two))
                    .unwrap()
                    .1,
                counts
                    .iter()
                    .filter(|(count, _)| *count == 2)
                    .min_by(|(_, card_one), (_, card_two)| card_one.cmp(card_two))
                    .unwrap()
                    .1,
            )
        } else if let Some((_, card)) = dbg!(counts)
            .iter()
            .filter(|(count, _)| *count == 2)
            .max_by(|(_, card_one), (_, card_two)| card_one.cmp(card_two))
        {
            println!("one_pair");
            CardsType::OnePair(*card)
        } else {
        
            CardsType::HighCard(*value.0.iter().max().unwrap())
        }
    }
}

fn part_one(input: &str) -> i32 {
    input
        .lines()
        .filter(|line| !line.is_empty())
        .map(Hand::from)
        .sorted()
        .enumerate()
        .inspect(|val| {
            dbg!(val, CardsType::from(&val.1.cards));
        })
        .map(|(i, hand)| (i as i32 + 1) * hand.bid)
        .sum()
}

fn part_two(input: &str) -> i32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_test() {
        let input = "32T3K 765
        T55J5 684
        KK677 28
        KTJJT 220
        QQQJA 483";
        assert_eq!(part_one(input), 6440);
    }

    #[test]
    fn part_two_test() {
        let input = "
        ";
        assert_eq!(part_two(input), 0);
    }
}
