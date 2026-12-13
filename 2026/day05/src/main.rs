use std::collections::HashSet;

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const PART1_PRESSES: usize = 3;
const MICROWAVE_MAX_DISPLAY: u64 = 9999;

#[derive(Clone, Copy)]
enum Button {
    Append { digits: u64, scale: u64 },
    Multiply(u64),
    Divide(u64),
    Replace { from: u64, to: u64 },
    Octal,
    Backspace,
}

impl Button {
    fn parse(label: &str) -> Self {
        let number = |text: &str| {
            text.parse::<u64>()
                .unwrap_or_else(|_| panic!("bad number in [{label}]"))
        };
        match label {
            "oct" => Self::Octal,
            "bksp" => Self::Backspace,
            _ => {
                if let Some(factor) = label.strip_prefix('*') {
                    Self::Multiply(number(factor))
                } else if let Some(divisor) = label.strip_prefix('/') {
                    Self::Divide(number(divisor))
                } else if let Some((from, to)) = label.split_once("->") {
                    Self::Replace {
                        from: number(from),
                        to: number(to),
                    }
                } else {
                    Self::Append {
                        digits: number(label),
                        scale: 10u64.pow(u32::try_from(label.len()).expect("labels are short")),
                    }
                }
            }
        }
    }

    fn press(self, display: u64) -> u64 {
        match self {
            Self::Append { digits, .. } if display == 0 => digits,
            Self::Append { digits, scale } => display * scale + digits,
            Self::Multiply(factor) => display * factor,
            Self::Divide(divisor) => display / divisor,
            Self::Replace { from, to } => {
                Self::map_digits_to_decimal(
                    display,
                    10,
                    |digit| if digit == from { to } else { digit },
                )
            }
            Self::Octal => Self::map_digits_to_decimal(display, 8, |digit| digit),
            Self::Backspace => display / 10,
        }
    }

    fn map_digits_to_decimal(mut value: u64, base: u64, map: impl Fn(u64) -> u64) -> u64 {
        let mut result = 0;
        let mut place = 1;
        loop {
            result += map(value % base) * place;
            value /= base;
            place *= 10;
            if value == 0 {
                return result;
            }
        }
    }
}

struct Calculator(Vec<Button>);

impl Calculator {
    fn parse(input: &str) -> Self {
        let labels = input
            .split_whitespace()
            .map(|token| {
                token
                    .strip_prefix('[')
                    .and_then(|t| t.strip_suffix(']'))
                    .unwrap_or_else(|| panic!("bad button {token}"))
            })
            .map(Button::parse);
        Self(labels.collect())
    }

    fn reachable_within(&self, presses: usize) -> HashSet<u64> {
        let mut seen = HashSet::from([0]);
        let mut frontier = vec![0];
        for _ in 0..presses {
            frontier = frontier
                .iter()
                .flat_map(|&display| self.0.iter().map(move |button| button.press(display)))
                .filter(|&display| seen.insert(display))
                .collect();
        }
        seen
    }

    fn slot(display: u64) -> usize {
        usize::try_from(display).expect("displays are bounded by the table size")
    }

    fn reachable_up_to(&self, max_display: u64) -> Vec<u64> {
        let mut seen = vec![false; Self::slot(max_display) + 1];
        seen[0] = true;
        let mut pending = vec![0];
        while let Some(display) = pending.pop() {
            for button in &self.0 {
                let next = button.press(display);
                if next <= max_display && !std::mem::replace(&mut seen[Self::slot(next)], true) {
                    pending.push(next);
                }
            }
        }
        (0..=max_display)
            .filter(|&display| seen[Self::slot(display)])
            .collect()
    }
}

fn part1(input: &str) -> u64 {
    Calculator::parse(input)
        .reachable_within(PART1_PRESSES)
        .iter()
        .sum()
}

fn part2(input: &str) -> u64 {
    Calculator::parse(input)
        .reachable_up_to(MICROWAVE_MAX_DISPLAY)
        .iter()
        .sum()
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
        assert_eq!(part1(TEST_INPUT_1), 4268);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 17661);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 35_332_647);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 42_533_537);
    }
}
