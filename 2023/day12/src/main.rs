const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const PART1_COPIES: usize = 1;
const PART2_COPIES: usize = 5;

struct ConditionReport {
    rows: Vec<ConditionRecord>,
}

impl ConditionReport {
    fn parse(input: &str, copies: usize) -> Self {
        let rows = input
            .lines()
            .map(|line| ConditionRecord::parse(line, copies))
            .collect();
        Self { rows }
    }

    fn arrangements(&self) -> usize {
        let mut counter = ArrangementCounter::default();
        self.rows.iter().map(|x| counter.count(x)).sum()
    }
}

struct ConditionRecord {
    springs: Vec<u8>,
    sizes: Vec<usize>,
}

impl ConditionRecord {
    fn parse(line: &str, copies: usize) -> Self {
        let (springs_str, sizes_str) = line.split_once(' ').expect("springs and sizes");
        let sizes: Vec<usize> = sizes_str
            .split(',')
            .map(|x| x.parse().expect("size"))
            .collect();

        let mut springs = Vec::with_capacity((springs_str.len() + 1) * copies);
        springs.push(b'.');
        for copy in 0..copies {
            if copy > 0 {
                springs.push(b'?');
            }
            springs.extend_from_slice(springs_str.as_bytes());
        }
        assert!(
            springs.iter().all(|c| matches!(c, b'.' | b'#' | b'?')),
            "springs are only '.', '#' or '?': {springs_str:?}"
        );

        Self {
            springs,
            sizes: sizes.repeat(copies),
        }
    }
}

#[derive(Default)]
struct ArrangementCounter {
    current: Vec<usize>,
    next: Vec<usize>,
}

impl ArrangementCounter {
    fn count(&mut self, record: &ConditionRecord) -> usize {
        let springs = &record.springs;
        let end = springs.len() + 1;

        self.current.clear();
        self.current.resize(end, 0);
        self.current[0] = 1;
        for (i, _) in springs.iter().take_while(|&&c| c != b'#').enumerate() {
            self.current[i + 1] = 1;
        }

        for &size in &record.sizes {
            self.next.clear();
            self.next.resize(end, 0);
            let mut group_length = 0;

            for (i, &c) in springs.iter().enumerate() {
                if c == b'.' {
                    group_length = 0;
                } else {
                    group_length += 1;
                }

                let mut ways = 0;
                if c != b'#' {
                    ways += self.next[i];
                }
                if group_length >= size && springs[i - size] != b'#' {
                    ways += self.current[i - size];
                }
                self.next[i + 1] = ways;
            }

            std::mem::swap(&mut self.current, &mut self.next);
        }

        self.current[springs.len()]
    }
}

fn part1(input: &str) -> usize {
    ConditionReport::parse(input, PART1_COPIES).arrangements()
}

fn part2(input: &str) -> usize {
    ConditionReport::parse(input, PART2_COPIES).arrangements()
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
        assert_eq!(part1(TEST_INPUT_1), 21);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 7857);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 525_152);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 28_606_137_449_920);
    }
}
