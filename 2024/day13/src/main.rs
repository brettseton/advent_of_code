const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const PART2_OFFSET: i64 = 10_000_000_000_000;

#[derive(Debug)]
struct Point {
    x: i64,
    y: i64,
}

impl Point {
    fn parse(line: &str) -> Self {
        let parts: Vec<&str> = line.split(", ").collect();
        let x = if parts[0].contains('+') {
            parts[0].split('+').nth(1).expect("x has a '+' value")
        } else {
            parts[0].split('=').nth(1).expect("x has a '=' value")
        }
        .parse::<i64>()
        .expect("x is an integer");

        let y = if parts[1].contains('+') {
            parts[1].split('+').nth(1).expect("y has a '+' value")
        } else {
            parts[1].split('=').nth(1).expect("y has a '=' value")
        }
        .parse::<i64>()
        .expect("y is an integer");

        Self { x, y }
    }
}

#[derive(Debug)]
struct ClawMachine {
    button_a: Point,
    button_b: Point,
    prize: Point,
}

impl ClawMachine {
    fn parse(machine: &str) -> Self {
        let lines: Vec<&str> = machine.lines().collect();
        Self {
            button_a: Point::parse(
                lines[0]
                    .strip_prefix("Button A: ")
                    .expect("line 1 starts with 'Button A: '"),
            ),
            button_b: Point::parse(
                lines[1]
                    .strip_prefix("Button B: ")
                    .expect("line 2 starts with 'Button B: '"),
            ),
            prize: Point::parse(
                lines[2]
                    .strip_prefix("Prize: ")
                    .expect("line 3 starts with 'Prize: '"),
            ),
        }
    }

    fn presses(&self, offset: i64) -> Option<(i64, i64)> {
        let prize_x = self.prize.x + offset;
        let prize_y = self.prize.y + offset;
        let numerator = (self.button_b.y * prize_x) - (self.button_b.x * prize_y);
        let denominator = (self.button_a.x * self.button_b.y) - (self.button_a.y * self.button_b.x);

        let x_remainder = numerator % denominator;

        if x_remainder != 0 {
            return None;
        }

        let a_presses = numerator / denominator;
        let b_presses = (prize_x - (a_presses * self.button_a.x)) / self.button_b.x;

        let y_result = a_presses * self.button_a.y + b_presses * self.button_b.y;
        (y_result == prize_y).then_some((a_presses, b_presses))
    }

    fn tokens(&self, offset: i64) -> Option<i64> {
        self.presses(offset)
            .map(|(a_presses, b_presses)| a_presses * 3 + b_presses)
    }
}

struct Arcade(Vec<ClawMachine>);

impl Arcade {
    fn parse(input: &str) -> Self {
        Self(input.split("\n\n").map(ClawMachine::parse).collect())
    }

    fn total_tokens(&self, offset: i64) -> i64 {
        self.0
            .iter()
            .filter_map(|machine| machine.tokens(offset))
            .sum()
    }
}

fn part1(input: &str) -> i64 {
    Arcade::parse(input).total_tokens(0)
}

fn part2(input: &str) -> i64 {
    Arcade::parse(input).total_tokens(PART2_OFFSET)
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
        assert_eq!(part1(TEST_INPUT_1), 480);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 39996);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 875_318_608_908);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 73_267_584_326_867);
    }
}
