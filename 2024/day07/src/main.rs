const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

#[derive(Debug)]
struct Expression {
    target: i64,
    numbers: Vec<i64>,
}

impl Expression {
    fn parse(line: &str) -> Self {
        let parts: Vec<&str> = line.split(':').collect();
        let target = parts[0].trim().parse().expect("the target is an integer");
        let numbers: Vec<i64> = parts[1]
            .split_whitespace()
            .map(|n| n.parse().expect("operands are integers"))
            .collect();
        Self { target, numbers }
    }

    fn reachable_with_add_mul(target: i64, nums: &[i64]) -> bool {
        if nums.len() == 1 {
            return nums[0] == target;
        }

        let last = nums[nums.len() - 1];
        let remaining = &nums[..nums.len() - 1];

        if target % last == 0 && Self::reachable_with_add_mul(target / last, remaining) {
            return true;
        }

        if target > last && Self::reachable_with_add_mul(target - last, remaining) {
            return true;
        }

        false
    }

    fn reachable_with_concat(target: i64, nums: &[i64]) -> bool {
        if nums.len() == 1 {
            return nums[0] == target;
        }

        let last = nums[nums.len() - 1];
        let remaining = &nums[..nums.len() - 1];

        if target % last == 0 && Self::reachable_with_concat(target / last, remaining) {
            return true;
        }

        let mut divisor = 1i64;
        let mut temp = last;
        loop {
            divisor *= 10;
            temp /= 10;
            if temp == 0 {
                break;
            }
        }

        if target > last
            && (target - last) % divisor == 0
            && Self::reachable_with_concat(target / divisor, remaining)
        {
            return true;
        }

        if target > last && Self::reachable_with_concat(target - last, remaining) {
            return true;
        }

        false
    }

    fn can_make_target_part1(&self) -> bool {
        Self::reachable_with_add_mul(self.target, &self.numbers)
    }

    fn can_make_target_part2(&self) -> bool {
        Self::reachable_with_concat(self.target, &self.numbers)
    }
}

struct Calibration {
    expressions: Vec<Expression>,
}

impl Calibration {
    fn parse(input: &str) -> Self {
        Self {
            expressions: input.lines().map(Expression::parse).collect(),
        }
    }

    fn total_with_add_mul(&self) -> i64 {
        self.expressions
            .iter()
            .map(|expr| {
                if expr.can_make_target_part1() {
                    expr.target
                } else {
                    0
                }
            })
            .sum()
    }

    fn total_with_concat(&self) -> i64 {
        self.expressions
            .iter()
            .map(|expr| {
                if expr.can_make_target_part2() {
                    expr.target
                } else {
                    0
                }
            })
            .sum()
    }
}

fn part1(input: &str) -> i64 {
    Calibration::parse(input).total_with_add_mul()
}

fn part2(input: &str) -> i64 {
    Calibration::parse(input).total_with_concat()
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
        assert_eq!(part1(TEST_INPUT_1), 3749);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 4_122_618_559_853);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 11387);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 227_615_740_238_334);
    }
}
