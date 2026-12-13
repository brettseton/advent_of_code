use std::cmp::Ordering;
use std::collections::HashMap;

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum HandType {
    FiveOfAKind,
    FourOfAKind,
    FullHouse,
    ThreeOfAKind,
    TwoPair,
    OnePair,
    HighCard,
}

impl HandType {
    fn from_counts(char_counts: &HashMap<char, usize>) -> Self {
        match char_counts.len() {
            1 => Self::FiveOfAKind,
            2 => {
                if let Some(4) = char_counts.values().max() {
                    Self::FourOfAKind
                } else {
                    Self::FullHouse
                }
            }
            3 => {
                if let Some(3) = char_counts.values().max() {
                    Self::ThreeOfAKind
                } else {
                    Self::TwoPair
                }
            }
            4 => Self::OnePair,
            _ => Self::HighCard,
        }
    }
}

#[derive(Clone, Copy)]
enum Rules {
    Standard,
    Jokers,
}

impl Rules {
    fn card_rank(self) -> &'static str {
        match self {
            Self::Standard => "AKQJT98765432",
            Self::Jokers => "AKQT98765432J",
        }
    }

    fn hand_type(self, cards: &str) -> HandType {
        let mut char_counts = HashMap::new();

        for c in cards.chars() {
            *char_counts.entry(c).or_insert(0) += 1;
        }

        if let Self::Jokers = self
            && let Some(&joker_count) = char_counts.get(&'J')
            && char_counts.len() > 1
        {
            let (largest_key, _largest_value) = char_counts
                .iter()
                .filter(|(k, _)| *k != &'J')
                .max_by_key(|&(_, &v)| v)
                .map(|(k, &v)| (*k, v))
                .unwrap_or(('J', 0));

            char_counts
                .entry(largest_key)
                .and_modify(|count| *count += joker_count)
                .or_insert(joker_count);

            char_counts.remove(&'J');
        }

        HandType::from_counts(&char_counts)
    }
}

struct Hand {
    cards: String,
    hand_type: HandType,
    bet: usize,
    rules: Rules,
}

impl Hand {
    fn parse(line: &str, rules: Rules) -> Self {
        let mut fields = line.split_whitespace();
        let cards = fields.next().expect("no hand?");
        let bet = fields.next().expect("no bet?").parse().expect("no bet?");
        Self {
            cards: cards.to_string(),
            hand_type: rules.hand_type(cards),
            bet,
            rules,
        }
    }

    fn cmp(&self, other: &Self) -> Ordering {
        let hand_type_cmp = self.hand_type.cmp(&other.hand_type);

        if hand_type_cmp != Ordering::Equal {
            return hand_type_cmp;
        }

        for (a, b) in self.cards.chars().zip(other.cards.chars()) {
            let card_cmp = self.card_cmp(a, b);
            if card_cmp != Ordering::Equal {
                return card_cmp;
            }
        }

        Ordering::Equal
    }

    fn card_cmp(&self, a: char, b: char) -> Ordering {
        let rank = self.rules.card_rank();
        rank.find(a).cmp(&rank.find(b))
    }
}

struct Game {
    hands: Vec<Hand>,
}

impl Game {
    fn parse(input: &str, rules: Rules) -> Self {
        Self {
            hands: input.lines().map(|line| Hand::parse(line, rules)).collect(),
        }
    }

    fn total_winnings(mut self) -> usize {
        self.hands.sort_by(|a, b| a.cmp(b));
        self.hands
            .iter()
            .rev()
            .enumerate()
            .map(|(pos, e)| e.bet * (pos + 1))
            .sum()
    }
}

fn part1(input: &str) -> usize {
    Game::parse(input, Rules::Standard).total_winnings()
}

fn part2(input: &str) -> usize {
    Game::parse(input, Rules::Jokers).total_winnings()
}

fn main() {
    println!("Part 1 test 1: {}", part1(TEST_INPUT_1));
    println!("Part 1 test 2: {}", part1(TEST_INPUT_2));

    println!("Part 2 test 1: {}", part2(TEST_INPUT_1));
    println!("Part 2 test 2: {}", part2(TEST_INPUT_2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1_part1() {
        assert_eq!(part1(TEST_INPUT_1), 6440);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 249390788);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 5905);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 248750248);
    }
}
