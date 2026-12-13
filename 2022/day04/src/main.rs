use std::fmt;

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

use std::marker::PhantomData;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Hash)]
struct SectionId<Role>(u32, PhantomData<Role>);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct StartRole;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct EndRole;

type StartId = SectionId<StartRole>;
type EndId = SectionId<EndRole>;

impl<Role> fmt::Display for SectionId<Role> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl<Role> SectionId<Role> {
    fn new(val: u32) -> Self {
        SectionId(val, PhantomData)
    }
}

impl PartialEq<SectionId<EndRole>> for SectionId<StartRole> {
    fn eq(&self, other: &SectionId<EndRole>) -> bool {
        self.0 == other.0
    }
}

impl PartialOrd<SectionId<EndRole>> for SectionId<StartRole> {
    fn partial_cmp(&self, other: &SectionId<EndRole>) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(&other.0)
    }
}

impl PartialEq<SectionId<StartRole>> for SectionId<EndRole> {
    fn eq(&self, other: &SectionId<StartRole>) -> bool {
        self.0 == other.0
    }
}

impl PartialOrd<SectionId<StartRole>> for SectionId<EndRole> {
    fn partial_cmp(&self, other: &SectionId<StartRole>) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(&other.0)
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
struct Range {
    start: StartId,
    end: EndId,
}

impl Range {
    fn parse(s: &str) -> Self {
        let (start_s, end_s) = s
            .split_once('-')
            .unwrap_or_else(|| panic!("Invalid range format (expected 'start-end'): {s}"));
        let start = StartId::new(start_s.parse().expect("bad range bound"));
        let end = EndId::new(end_s.parse().expect("bad range bound"));
        assert!(
            start.0 <= end.0,
            "Range start ({start}) is greater than end ({end})"
        );
        Range { start, end }
    }

    fn contains(&self, other: &Range) -> bool {
        self.start.0 <= other.start.0 && self.end.0 >= other.end.0
    }

    fn overlaps(&self, other: &Range) -> bool {
        self.start <= other.end && self.end >= other.start
    }
}

struct Pairs(Vec<(Range, Range)>);

impl Pairs {
    fn parse(input: &str) -> Self {
        Self(
            input
                .lines()
                .filter(|l| !l.is_empty())
                .map(|line| {
                    let (r1, r2) = line
                        .split_once(',')
                        .unwrap_or_else(|| panic!("Invalid line format: {line}"));
                    (Range::parse(r1), Range::parse(r2))
                })
                .collect(),
        )
    }

    fn count_containing(&self) -> usize {
        self.0
            .iter()
            .filter(|(r1, r2)| r1.contains(r2) || r2.contains(r1))
            .count()
    }

    fn count_overlapping(&self) -> usize {
        self.0.iter().filter(|(r1, r2)| r1.overlaps(r2)).count()
    }
}

fn part1(input: &str) -> usize {
    Pairs::parse(input).count_containing()
}

fn part2(input: &str) -> usize {
    Pairs::parse(input).count_overlapping()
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
        assert_eq!(part1(TEST_INPUT_1), 2);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 540);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 4);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 872);
    }
}
