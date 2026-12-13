const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");
const TEST_INPUT_3: &str = include_str!("../input/test3.txt");

struct CalibrationDocument<'a> {
    lines: Vec<&'a str>,
}

impl<'a> CalibrationDocument<'a> {
    fn parse(input: &'a str) -> Self {
        Self {
            lines: input.lines().collect(),
        }
    }

    fn digit_sum(&self) -> u32 {
        self.lines
            .iter()
            .map(|line| {
                let first = line.chars().find(|ch| ch.is_ascii_digit());
                let last = line.chars().rev().find(|ch| ch.is_ascii_digit());
                let value = |c: Option<char>| c.map_or(0, |c| c.to_digit(10).unwrap());
                value(first) * 10 + value(last)
            })
            .sum()
    }

    fn word_sum(&self) -> u32 {
        self.lines.iter().map(|line| Self::line_value(line)).sum()
    }

    fn check_pattern(
        mut iter: impl Iterator<Item = char>,
        pattern: &str,
        value: u32,
    ) -> Option<u32> {
        for expected_char in pattern.chars() {
            if iter.next()? != expected_char {
                return None;
            }
        }

        iter.next();
        Some(value)
    }

    fn check_pattern_rev(
        iter: &mut std::iter::Peekable<std::iter::Rev<std::str::Chars>>,
        pattern: &str,
        value: u32,
    ) -> Option<u32> {
        let mut iter_clone = iter.clone();
        for expected_char in pattern.chars() {
            if iter_clone.next()? != expected_char {
                return None;
            }
        }

        iter_clone.next();
        Some(value)
    }

    fn line_value(line: &str) -> u32 {
        let mut d1 = 0;
        let mut chars = line.chars().peekable();

        while let Some(ch) = chars.next() {
            if let Some(value) = match ch {
                'o' => Self::check_pattern(&mut chars.clone(), "ne", 1),
                't' => Self::check_pattern(&mut chars.clone(), "wo", 2)
                    .or_else(|| Self::check_pattern(&mut chars.clone(), "hree", 3)),
                'f' => Self::check_pattern(&mut chars.clone(), "our", 4)
                    .or_else(|| Self::check_pattern(&mut chars.clone(), "ive", 5)),
                's' => Self::check_pattern(&mut chars.clone(), "ix", 6)
                    .or_else(|| Self::check_pattern(&mut chars.clone(), "even", 7)),
                'e' => Self::check_pattern(&mut chars.clone(), "ight", 8),
                'n' => Self::check_pattern(&mut chars.clone(), "ine", 9),
                _ => None,
            } {
                d1 = value;
                break;
            }

            if ch.is_ascii_digit() {
                d1 = ch.to_digit(10).expect("couldn't get number");
                break;
            }
        }

        let mut d2 = 0;
        let mut chars_rev = line.chars().rev().peekable();

        while let Some(ch) = chars_rev.next() {
            if let Some(value) = match ch {
                'e' => Self::check_pattern_rev(&mut chars_rev, "no", 1)
                    .or_else(|| Self::check_pattern_rev(&mut chars_rev, "erht", 3))
                    .or_else(|| Self::check_pattern_rev(&mut chars_rev, "vif", 5))
                    .or_else(|| Self::check_pattern_rev(&mut chars_rev, "nin", 9)),
                'o' => Self::check_pattern_rev(&mut chars_rev, "wt", 2),
                'r' => Self::check_pattern_rev(&mut chars_rev, "uof", 4),
                'x' => Self::check_pattern_rev(&mut chars_rev, "is", 6),
                'n' => Self::check_pattern_rev(&mut chars_rev, "eves", 7),
                't' => Self::check_pattern_rev(&mut chars_rev, "hgie", 8),
                _ => None,
            } {
                d2 = value;
                break;
            }

            if ch.is_ascii_digit() {
                d2 = ch.to_digit(10).expect("couldn't get number");
                break;
            }
        }

        d1 * 10 + d2
    }
}

fn part1(input: &str) -> u32 {
    CalibrationDocument::parse(input).digit_sum()
}

fn part2(input: &str) -> u32 {
    CalibrationDocument::parse(input).word_sum()
}

fn main() {
    println!("Part 1 test 1: {}", part1(TEST_INPUT_1));
    println!("Part 1 test 2: {}", part1(TEST_INPUT_2));

    println!("Part 2 test 3: {}", part2(TEST_INPUT_3));
    println!("Part 2 test 2: {}", part2(TEST_INPUT_2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1_part1() {
        assert_eq!(part1(TEST_INPUT_1), 142);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 54953);
    }

    #[test]
    fn test3_part2() {
        assert_eq!(part2(TEST_INPUT_3), 281);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 53868);
    }
}
