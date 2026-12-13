const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

struct Snafu(i64);

impl Snafu {
    fn parse(input: &str) -> Self {
        Self(input.lines().map(Self::parse_number).sum())
    }

    fn parse_number(snafu: &str) -> i64 {
        snafu.chars().fold(0, |acc, c| {
            acc * 5
                + match c {
                    '2' => 2,
                    '1' => 1,
                    '0' => 0,
                    '-' => -1,
                    '=' => -2,
                    _ => panic!("Invalid SNAFU digit '{c}' in input '{snafu}'"),
                }
        })
    }

    fn encode(&self) -> String {
        let mut n = self.0;
        if n == 0 {
            return "0".to_string();
        }
        let mut res = String::new();
        while n > 0 {
            let (digit, carry) = match n % 5 {
                0 => ('0', 0),
                1 => ('1', 0),
                2 => ('2', 0),
                3 => ('=', 1),
                4 => ('-', 1),
                _ => unreachable!("n % 5 is in 0..5"),
            };
            res.push(digit);
            n = n / 5 + carry;
        }
        res.chars().rev().collect()
    }
}

fn part1(input: &str) -> String {
    Snafu::parse(input).encode()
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
        assert_eq!(part1(TEST_INPUT_1), "2=-1=0");
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), "2-2--02=1---1200=0-1");
    }
}
