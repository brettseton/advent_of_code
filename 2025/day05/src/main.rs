const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

#[derive(Clone, Copy)]
struct Range {
    start: i64,
    end: i64,
}

impl Range {
    fn parse(line: &str) -> Self {
        let (start, end) = line
            .split_once('-')
            .unwrap_or_else(|| panic!("bad range {line:?}"));
        let start = start
            .trim()
            .parse()
            .unwrap_or_else(|_| panic!("bad start in {line:?}"));
        let end = end
            .trim()
            .parse()
            .unwrap_or_else(|_| panic!("bad end in {line:?}"));
        assert!(start <= end, "range start after end in {line:?}");
        Self { start, end }
    }

    fn contains(&self, id: i64) -> bool {
        id >= self.start && id <= self.end
    }

    fn len(&self) -> i64 {
        self.end - self.start + 1
    }

    fn intersects(&self, other: &Range) -> bool {
        self.start <= other.end && other.start <= self.end
    }

    fn merge(&self, other: &Range) -> Range {
        Range {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        }
    }
}

struct Inventory {
    fresh: Vec<Range>,
    ids: Vec<i64>,
}

impl Inventory {
    fn parse(input: &str) -> Self {
        let mut lines = input.lines();
        let mut ranges: Vec<Range> = lines
            .by_ref()
            .take_while(|line| !line.trim().is_empty())
            .map(Range::parse)
            .collect();
        assert!(!ranges.is_empty(), "no ranges in input");
        let ids = lines
            .map(|line| {
                line.trim()
                    .parse()
                    .unwrap_or_else(|_| panic!("bad id {line:?}"))
            })
            .collect();

        ranges.sort_by_key(|r| r.start);
        let mut fresh: Vec<Range> = Vec::new();
        for range in ranges {
            match fresh.last_mut() {
                Some(last) if last.intersects(&range) => *last = last.merge(&range),
                _ => fresh.push(range),
            }
        }
        Self { fresh, ids }
    }

    fn fresh_available(&self) -> usize {
        self.ids
            .iter()
            .filter(|&&id| self.fresh.iter().any(|r| r.contains(id)))
            .count()
    }

    fn fresh_total(&self) -> i64 {
        self.fresh.iter().map(Range::len).sum()
    }
}

fn part1(input: &str) -> usize {
    Inventory::parse(input).fresh_available()
}

fn part2(input: &str) -> i64 {
    Inventory::parse(input).fresh_total()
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
        assert_eq!(part1(TEST_INPUT_1), 3);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 577);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 14);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 350_513_176_552_950);
    }
}
