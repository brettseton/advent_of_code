const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

use std::str::FromStr;

#[derive(Debug, Clone)]
enum Operation {
    Add(u64),
    Mul(u64),
    Square,
}

impl FromStr for Operation {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let op_str = s
            .strip_prefix("Operation: new = old ")
            .ok_or("Invalid op prefix")?;
        let parts: Vec<&str> = op_str.split_whitespace().collect();

        match (parts.first().copied(), parts.get(1).copied()) {
            (Some("*"), Some("old")) => Ok(Self::Square),
            (Some("*"), Some(n)) => n
                .parse()
                .map(Self::Mul)
                .map_err(|e| format!("Invalid mul arg: {e}")),
            (Some("+"), Some(n)) => n
                .parse()
                .map(Self::Add)
                .map_err(|e| format!("Invalid add arg: {e}")),
            _ => Err(format!("Unknown operation format: {s}")),
        }
    }
}

impl Operation {
    fn apply(&self, old: u64) -> u64 {
        match self {
            Self::Add(n) => old + n,
            Self::Mul(n) => old * n,
            Self::Square => old * old,
        }
    }
}

#[derive(Debug, Clone)]
struct Monkey {
    items: Vec<u64>,
    operation: Operation,
    test_divisor: u64,
    true_target: usize,
    false_target: usize,
    inspection_count: usize,
}

impl FromStr for Monkey {
    type Err = String;

    fn from_str(block: &str) -> Result<Self, Self::Err> {
        let lines: Vec<&str> = block.lines().map(str::trim).collect();
        if lines.len() < 6 {
            return Err("Incomplete monkey block".to_string());
        }

        let items = lines[1]
            .strip_prefix("Starting items: ")
            .ok_or("Missing items line")?
            .split(", ")
            .map(|s| s.parse().map_err(|e| format!("Invalid item: {e}")))
            .collect::<Result<Vec<_>, _>>()?;

        let operation = lines[2].parse()?;
        let test_divisor = lines[3]
            .strip_prefix("Test: divisible by ")
            .ok_or("Missing test")?
            .parse()
            .map_err(|e| format!("Invalid divisor: {e}"))?;
        let true_target = lines[4]
            .strip_prefix("If true: throw to monkey ")
            .ok_or("Missing true target")?
            .parse()
            .map_err(|e| format!("Invalid true target: {e}"))?;
        let false_target = lines[5]
            .strip_prefix("If false: throw to monkey ")
            .ok_or("Missing false target")?
            .parse()
            .map_err(|e| format!("Invalid false target: {e}"))?;

        Ok(Self {
            items,
            operation,
            test_divisor,
            true_target,
            false_target,
            inspection_count: 0,
        })
    }
}

#[derive(Clone, Copy)]
enum Relief {
    DivideByThree,
    None,
}

struct MonkeySimulation {
    monkeys: Vec<Monkey>,
    common_multiple: u64,
}

impl MonkeySimulation {
    fn try_new(input: &str) -> Result<Self, String> {
        let monkeys = input
            .trim()
            .split("\n\n")
            .map(str::parse::<Monkey>)
            .collect::<Result<Vec<_>, _>>()?;
        let common_multiple: u64 = monkeys.iter().map(|m| m.test_divisor).product();
        assert!(
            common_multiple < 1 << 32,
            "divisor product {common_multiple} must fit in 32 bits so worry levels cannot overflow"
        );
        Ok(Self {
            monkeys,
            common_multiple,
        })
    }

    fn inspect(&self, monkey: usize, worry: u64, relief: Relief) -> (usize, u64) {
        let current = &self.monkeys[monkey];
        let mut worry = current.operation.apply(worry);
        if let Relief::DivideByThree = relief {
            worry /= 3;
        }
        worry %= self.common_multiple;
        let target = if worry.is_multiple_of(current.test_divisor) {
            current.true_target
        } else {
            current.false_target
        };
        (target, worry)
    }

    fn count_item(
        &self,
        start: usize,
        item: u64,
        rounds: usize,
        relief: Relief,
        counts: &mut [usize],
    ) {
        let mut states = vec![(start, item)];
        let mut advances: Vec<bool> = Vec::new();
        let mut rounds_done = 0;
        let mut tortoise = 0;
        let mut power = 1;
        let (cycle_start, cycle_end) = loop {
            if rounds_done == rounds {
                for &(monkey, _) in &states[..advances.len()] {
                    counts[monkey] += 1;
                }
                return;
            }
            let (monkey, worry) = *states.last().expect("states is never empty");
            let (target, next_worry) = self.inspect(monkey, worry, relief);
            let advance = target <= monkey;
            rounds_done += usize::from(advance);
            advances.push(advance);
            states.push((target, next_worry));
            let newest = states.len() - 1;
            if states[newest] == states[tortoise] {
                let length = newest - tortoise;
                let start = (0..states.len())
                    .find(|&i| states[i] == states[i + length])
                    .expect("a repeated state has a first occurrence");
                break (start, start + length);
            }
            if newest - tortoise == power {
                tortoise = newest;
                power *= 2;
            }
        };
        let prefix_rounds = advances[..cycle_start].iter().filter(|&&a| a).count();
        let cycle_rounds = advances[cycle_start..cycle_end]
            .iter()
            .filter(|&&a| a)
            .count();
        assert!(cycle_rounds > 0, "the item cycle has at least one round");
        let remaining = rounds - prefix_rounds;
        let full_cycles = (remaining - 1) / cycle_rounds;
        let mut leftover = remaining - full_cycles * cycle_rounds;
        for &(monkey, _) in &states[..cycle_start] {
            counts[monkey] += 1;
        }
        for (&(monkey, _), &advance) in states[cycle_start..cycle_end]
            .iter()
            .zip(&advances[cycle_start..cycle_end])
        {
            counts[monkey] += full_cycles;
            if leftover > 0 {
                counts[monkey] += 1;
                leftover -= usize::from(advance);
            }
        }
    }

    fn run(mut self, rounds: usize, relief: Relief) -> Self {
        let mut counts = vec![0usize; self.monkeys.len()];
        for start in 0..self.monkeys.len() {
            for &item in &self.monkeys[start].items {
                self.count_item(start, item, rounds, relief, &mut counts);
            }
        }
        for (monkey, count) in self.monkeys.iter_mut().zip(counts) {
            monkey.inspection_count = count;
        }
        self
    }

    fn monkey_business(&self) -> i64 {
        let mut counts: Vec<_> = self.monkeys.iter().map(|m| m.inspection_count).collect();
        counts.sort_unstable_by(|a, b| b.cmp(a));
        counts
            .iter()
            .take(2)
            .map(|&c| i64::try_from(c).expect("inspection count fits in i64"))
            .product()
    }
}

fn part1(input: &str) -> i64 {
    MonkeySimulation::try_new(input)
        .expect("Failed to parse input")
        .run(20, Relief::DivideByThree)
        .monkey_business()
}

fn part2(input: &str) -> i64 {
    MonkeySimulation::try_new(input)
        .expect("Failed to parse input")
        .run(10000, Relief::None)
        .monkey_business()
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
        assert_eq!(part1(TEST_INPUT_1), 10605);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 78960);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 2_713_310_158);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 14_561_971_968);
    }
}
