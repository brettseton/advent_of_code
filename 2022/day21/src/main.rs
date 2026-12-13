use std::collections::HashMap;

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const ROOT: &str = "root";
const HUMN: &str = "humn";

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Monkey(String);

impl From<&str> for Monkey {
    fn from(s: &str) -> Self {
        Self(s.to_string())
    }
}

impl AsRef<str> for Monkey {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy)]
enum Operator {
    Add,
    Sub,
    Mul,
    Div,
}

impl Operator {
    fn parse(c: char) -> Self {
        match c {
            '+' => Self::Add,
            '-' => Self::Sub,
            '*' => Self::Mul,
            '/' => Self::Div,
            _ => panic!("Unknown operator: {c}"),
        }
    }

    fn apply(&self, left: i64, right: i64) -> i64 {
        match self {
            Self::Add => left + right,
            Self::Sub => left - right,
            Self::Mul => left * right,
            Self::Div => left / right,
        }
    }

    fn inverse_left(&self, target: i64, right_val: i64) -> i64 {
        match self {
            Self::Add => target - right_val,
            Self::Sub => target + right_val,
            Self::Mul => target / right_val,
            Self::Div => target * right_val,
        }
    }

    fn inverse_right(&self, target: i64, left_val: i64) -> i64 {
        match self {
            Self::Add => target - left_val,
            Self::Sub => left_val - target,
            Self::Mul => target / left_val,
            Self::Div => left_val / target,
        }
    }
}

enum Job {
    Number(i64),
    Operation(Monkey, Operator, Monkey),
}

impl Job {
    fn parse(s: &str) -> Self {
        if let Ok(num) = s.parse::<i64>() {
            Self::Number(num)
        } else {
            let parts: Vec<&str> = s.split_whitespace().collect();
            assert!(parts.len() == 3, "Invalid job format: {s}");
            let op = Operator::parse(parts[1].chars().next().expect("Empty operator"));
            Self::Operation(Monkey::from(parts[0]), op, Monkey::from(parts[2]))
        }
    }
}

struct Monkeys(HashMap<Monkey, Job>);

impl Monkeys {
    fn parse(input: &str) -> Self {
        Self(
            input
                .lines()
                .filter(|l| !l.is_empty())
                .map(|l| {
                    let (name, job) = l
                        .split_once(": ")
                        .unwrap_or_else(|| panic!("Invalid line format: {l}"));
                    (Monkey::from(name), Job::parse(job))
                })
                .collect(),
        )
    }

    fn root_value(&self) -> i64 {
        self.evaluate(&Monkey::from(ROOT))
    }

    fn evaluate(&self, name: &Monkey) -> i64 {
        match self
            .0
            .get(name)
            .unwrap_or_else(|| panic!("Monkey not found: {}", name.as_ref()))
        {
            Job::Number(n) => *n,
            Job::Operation(left, op, right) => {
                let left_val = self.evaluate(left);
                let right_val = self.evaluate(right);
                op.apply(left_val, right_val)
            }
        }
    }

    fn has_humn(&self, name: &Monkey) -> bool {
        if name.as_ref() == HUMN {
            return true;
        }
        match self
            .0
            .get(name)
            .unwrap_or_else(|| panic!("Monkey not found: {}", name.as_ref()))
        {
            Job::Number(_) => false,
            Job::Operation(left, _, right) => self.has_humn(left) || self.has_humn(right),
        }
    }

    fn solve_for(&self, name: &Monkey, target: i64) -> i64 {
        if name.as_ref() == HUMN {
            return target;
        }

        match self
            .0
            .get(name)
            .unwrap_or_else(|| panic!("Monkey not found: {}", name.as_ref()))
        {
            Job::Number(_) => panic!(
                "Reached constant while solving for human path: {}",
                name.as_ref()
            ),
            Job::Operation(left, op, right) => {
                if self.has_humn(left) {
                    let right_val = self.evaluate(right);
                    let new_target = op.inverse_left(target, right_val);
                    self.solve_for(left, new_target)
                } else {
                    let left_val = self.evaluate(left);
                    let new_target = op.inverse_right(target, left_val);
                    self.solve_for(right, new_target)
                }
            }
        }
    }

    fn get_yell_number(&self) -> i64 {
        let (left, right) = match self
            .0
            .get(&Monkey::from(ROOT))
            .expect("Root monkey not found")
        {
            Job::Operation(l, _, r) => (l, r),
            _ => panic!("Root monkey must have an operation job"),
        };

        if self.has_humn(left) {
            let target = self.evaluate(right);
            self.solve_for(left, target)
        } else {
            let target = self.evaluate(left);
            self.solve_for(right, target)
        }
    }
}

fn part1(input: &str) -> i64 {
    Monkeys::parse(input).root_value()
}

fn part2(input: &str) -> i64 {
    Monkeys::parse(input).get_yell_number()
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
        assert_eq!(part1(TEST_INPUT_1), 152);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 268597611536314);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 301);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 3451534022348);
    }
}
