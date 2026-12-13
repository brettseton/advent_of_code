const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

use std::cmp::Ordering;

#[derive(Debug, Clone, Eq, PartialEq)]
enum Packet {
    Int(u32),
    List(Vec<Packet>),
}

impl Ord for Packet {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Int(l), Self::Int(r)) => l.cmp(r),
            (Self::List(l), Self::List(r)) => l.cmp(r),
            (Self::Int(l), Self::List(_)) => Self::List(vec![Self::Int(*l)]).cmp(other),
            (Self::List(_), Self::Int(r)) => self.cmp(&Self::List(vec![Self::Int(*r)])),
        }
    }
}

impl PartialOrd for Packet {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Packet {
    fn parse(s: &str) -> Self {
        Self::parse_chars(&mut s.chars().peekable())
    }

    fn parse_chars(chars: &mut std::iter::Peekable<std::str::Chars>) -> Self {
        match chars.peek() {
            Some('[') => {
                chars.next();
                let mut list = Vec::new();
                while let Some(&c) = chars.peek() {
                    if c == ']' {
                        chars.next();
                        return Self::List(list);
                    }
                    if c == ',' {
                        chars.next();
                    } else {
                        list.push(Self::parse_chars(chars));
                    }
                }
                panic!("Incomplete list: missing closing bracket")
            }
            Some(c) if c.is_ascii_digit() => {
                let mut n = 0;
                while let Some(d) = chars.peek().and_then(|c| c.to_digit(10)) {
                    n = n * 10 + d;
                    chars.next();
                }
                Self::Int(n)
            }
            Some(c) => panic!("Unexpected character: {c}"),
            None => panic!("Unexpected end of input"),
        }
    }
}

struct PacketPair<'a> {
    index: usize,
    left: &'a Packet,
    right: &'a Packet,
}

impl<'a> PacketPair<'a> {
    fn new(index: usize, left: &'a Packet, right: &'a Packet) -> Self {
        Self { index, left, right }
    }

    fn is_ordered_correctly(&self) -> bool {
        self.left <= self.right
    }
}

struct TwoSixDecoder;

impl TwoSixDecoder {
    fn decode(&self, packets: &[Packet]) -> usize {
        let d2 = Packet::List(vec![Packet::List(vec![Packet::Int(2)])]);
        let d6 = Packet::List(vec![Packet::List(vec![Packet::Int(6)])]);

        let i2 = packets.iter().filter(|&p| p < &d2).count() + 1;
        let i6 = packets.iter().filter(|&p| p < &d6).count() + 2;

        i2 * i6
    }
}

struct PairOrderValidator;

impl PairOrderValidator {
    fn sum_ordered_indices(&self, packets: &[Packet]) -> usize {
        packets
            .chunks(2)
            .enumerate()
            .filter_map(|(i, chunk)| {
                let pair = PacketPair::new(i + 1, &chunk[0], &chunk[1]);
                pair.is_ordered_correctly().then_some(pair.index)
            })
            .sum()
    }
}

struct Signal {
    packets: Vec<Packet>,
}

impl Signal {
    fn parse(input: &str) -> Self {
        Self {
            packets: input
                .lines()
                .filter(|line| !line.is_empty())
                .map(Packet::parse)
                .collect(),
        }
    }

    fn ordered_indices_sum(&self) -> usize {
        PairOrderValidator.sum_ordered_indices(&self.packets)
    }

    fn decoder_key(&self) -> usize {
        TwoSixDecoder.decode(&self.packets)
    }
}

fn part1(input: &str) -> usize {
    Signal::parse(input).ordered_indices_sum()
}

fn part2(input: &str) -> usize {
    Signal::parse(input).decoder_key()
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
        assert_eq!(part1(TEST_INPUT_1), 13);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 5808);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 140);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 22713);
    }
}
