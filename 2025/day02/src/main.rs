use std::collections::HashSet;

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

struct Range {
    start: i64,
    end: i64,
}

impl Range {
    fn parse(text: &str) -> Self {
        let (start, end) = text
            .split_once('-')
            .unwrap_or_else(|| panic!("bad range {text:?}"));
        Self {
            start: start
                .trim()
                .parse()
                .unwrap_or_else(|_| panic!("bad start in {text:?}")),
            end: end
                .trim()
                .parse()
                .unwrap_or_else(|_| panic!("bad end in {text:?}")),
        }
    }
}

struct PatternGenerator {
    sub_len: u32,
    multiplier: i64,
}

impl PatternGenerator {
    fn new(len: u32, sub_len: u32) -> Self {
        let reps = len / sub_len;
        let shift = 10_i64.pow(sub_len);
        let mut multiplier = 0_i64;
        for _ in 0..reps {
            multiplier = multiplier.saturating_mul(shift).saturating_add(1);
        }
        Self {
            sub_len,
            multiplier,
        }
    }

    fn generate_in_range(&self, range: &Range, found: &mut HashSet<i64>) {
        let p_min = 10_i64.pow(self.sub_len - 1);
        let p_max = 10_i64.pow(self.sub_len) - 1;

        let start_p = (range.start + self.multiplier - 1) / self.multiplier;
        let end_p = range.end / self.multiplier;

        let effective_min = p_min.max(start_p);
        let effective_max = p_max.min(end_p);

        if effective_min <= effective_max {
            for p in effective_min..=effective_max {
                found.insert(p * self.multiplier);
            }
        }
    }
}

trait LengthStrategy {
    fn sub_lengths(&self, len: u32) -> Vec<u32>;
}

struct HalfLengthStrategy;

impl LengthStrategy for HalfLengthStrategy {
    fn sub_lengths(&self, len: u32) -> Vec<u32> {
        if len.is_multiple_of(2) {
            vec![len / 2]
        } else {
            Vec::new()
        }
    }
}

struct AnyDivisorStrategy;

impl LengthStrategy for AnyDivisorStrategy {
    fn sub_lengths(&self, len: u32) -> Vec<u32> {
        (1..=len / 2).filter(|&sl| len.is_multiple_of(sl)).collect()
    }
}

struct Ranges(Vec<Range>);

impl Ranges {
    fn parse(input: &str) -> Self {
        Self(
            input
                .split(',')
                .map(str::trim)
                .filter(|text| !text.is_empty())
                .map(Range::parse)
                .collect(),
        )
    }

    fn invalid_sum(&self, strategy: &impl LengthStrategy) -> i64 {
        let mut total_sum = 0;

        for range in &self.0 {
            let mut found = HashSet::new();
            let min_len = range.start.checked_ilog10().unwrap_or(0) + 1;
            let max_len = range.end.checked_ilog10().unwrap_or(0) + 1;

            for len in min_len..=max_len {
                for sub_len in strategy.sub_lengths(len) {
                    let generator = PatternGenerator::new(len, sub_len);
                    generator.generate_in_range(range, &mut found);
                }
            }
            total_sum += found.iter().sum::<i64>();
        }

        total_sum
    }
}

fn part1(input: &str) -> i64 {
    Ranges::parse(input).invalid_sum(&HalfLengthStrategy)
}

fn part2(input: &str) -> i64 {
    Ranges::parse(input).invalid_sum(&AnyDivisorStrategy)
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
        assert_eq!(part1(TEST_INPUT_1), 1_227_775_554);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 38_437_576_669);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 4_174_379_265);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 49_046_150_754);
    }
}
