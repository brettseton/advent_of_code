const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const FIT_LIMIT: i32 = 6;

struct Pattern {
    heights: Vec<i32>,
    is_lock: bool,
}

impl Pattern {
    fn parse(rows: &[String]) -> Self {
        let is_lock = rows[0].chars().all(|c| c == '#');
        Self {
            heights: Self::column_heights(rows, is_lock),
            is_lock,
        }
    }

    fn column_heights(pattern: &[String], is_lock: bool) -> Vec<i32> {
        let mut heights = vec![];
        let height = i32::try_from(pattern.len()).expect("value fits in i32") - 1;

        for col in 0..pattern[0].len() {
            if is_lock {
                let mut pin_height = 0;
                for (row, line) in pattern.iter().enumerate() {
                    if line
                        .chars()
                        .nth(col)
                        .expect("every row is as wide as the first")
                        == '#'
                    {
                        pin_height = i32::try_from(row).expect("value fits in i32");
                    }
                }
                heights.push(pin_height);
            } else {
                let mut key_height = 0;
                for (row, line) in pattern.iter().enumerate().rev() {
                    if line
                        .chars()
                        .nth(col)
                        .expect("every row is as wide as the first")
                        == '#'
                    {
                        key_height = height - i32::try_from(row).expect("value fits in i32");
                    }
                }
                heights.push(key_height);
            }
        }
        heights
    }

    fn fits(&self, key: &Self) -> bool {
        self.heights
            .iter()
            .zip(key.heights.iter())
            .all(|(l, k)| l + k < FIT_LIMIT)
    }
}

struct Schematics(Vec<Pattern>);

impl Schematics {
    fn parse(input: &str) -> Self {
        let mut patterns = vec![];
        let mut current_pattern: Vec<String> = vec![];

        for line in input.lines() {
            if line.is_empty() && !current_pattern.is_empty() {
                patterns.push(Pattern::parse(&current_pattern));
                current_pattern.clear();
            } else if !line.is_empty() {
                current_pattern.push(line.to_string());
            }
        }

        if !current_pattern.is_empty() {
            patterns.push(Pattern::parse(&current_pattern));
        }

        Self(patterns)
    }

    fn fitting_pairs(&self) -> i32 {
        let locks: Vec<_> = self.0.iter().filter(|p| p.is_lock).collect();
        let keys: Vec<_> = self.0.iter().filter(|p| !p.is_lock).collect();

        let mut valid_pairs = 0;
        for lock in locks {
            for key in &keys {
                if lock.fits(key) {
                    valid_pairs += 1;
                }
            }
        }

        valid_pairs
    }
}

fn part1(input: &str) -> i32 {
    Schematics::parse(input).fitting_pairs()
}

fn main() {
    println!("Part 1 test 1: {}", part1(TEST_INPUT_1));
    println!("Part 1 test 2: {}", part1(TEST_INPUT_2));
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
        assert_eq!(part1(TEST_INPUT_2), 3608);
    }
}
