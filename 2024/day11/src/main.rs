use std::collections::HashMap;

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

struct Stones(Vec<u64>);

struct StoneGraph {
    ids: HashMap<u64, usize>,
    successors: Vec<(usize, Option<usize>)>,
    counts: Vec<u64>,
}

impl Stones {
    fn parse(input: &str) -> Self {
        Self(
            input
                .lines()
                .next()
                .unwrap_or("")
                .split_whitespace()
                .map(|s| s.parse::<u64>().expect("stones are integers"))
                .collect(),
        )
    }

    fn total_after(&self, blinks: usize) -> u64 {
        StoneGraph::total_after(&self.0, blinks)
    }
}

impl StoneGraph {
    fn intern(ids: &mut HashMap<u64, usize>, values: &mut Vec<u64>, value: u64) -> usize {
        *ids.entry(value).or_insert_with(|| {
            values.push(value);
            values.len() - 1
        })
    }

    fn blink(stone: u64) -> (u64, Option<u64>) {
        if stone == 0 {
            return (1, None);
        }
        let digits = stone.ilog10() + 1;
        if digits.is_multiple_of(2) {
            let divisor = 10_u64.pow(digits / 2);
            (stone / divisor, Some(stone % divisor))
        } else {
            (stone * 2024, None)
        }
    }

    fn new(roots: &[u64]) -> Self {
        let mut ids = HashMap::new();
        let mut values = Vec::new();
        for &root in roots {
            Self::intern(&mut ids, &mut values, root);
        }
        let mut successors = Vec::new();
        while successors.len() < values.len() {
            let (first, second) = Self::blink(values[successors.len()]);
            let first = Self::intern(&mut ids, &mut values, first);
            let second = second.map(|v| Self::intern(&mut ids, &mut values, v));
            successors.push((first, second));
        }
        let mut counts = vec![0; values.len()];
        for root in roots {
            counts[ids[root]] += 1;
        }
        Self {
            ids,
            successors,
            counts,
        }
    }

    fn step(&mut self) {
        let mut next = vec![0; self.counts.len()];
        for (&(first, second), &count) in self.successors.iter().zip(&self.counts) {
            next[first] += count;
            if let Some(second) = second {
                next[second] += count;
            }
        }
        self.counts = next;
    }

    fn total_after(roots: &[u64], blinks: usize) -> u64 {
        let mut graph = Self::new(roots);
        assert_eq!(
            graph.ids.len(),
            graph.successors.len(),
            "every stone id has a successor entry"
        );
        for _ in 0..blinks {
            graph.step();
        }
        graph.counts.iter().sum()
    }
}

fn part1(input: &str) -> i32 {
    i32::try_from(Stones::parse(input).total_after(25)).expect("part 1 total fits in i32")
}

fn part2(input: &str) -> i64 {
    Stones::parse(input).total_after(75).cast_signed()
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
        assert_eq!(part1(TEST_INPUT_1), 55312);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 193_269);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 65_601_038_650_482);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 228_449_040_027_793);
    }
}
