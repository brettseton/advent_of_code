const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");
const TEST_INPUT_3: &str = include_str!("../input/test3.txt");

enum Instruction {
    Mul(u32, u32),
    Do,
    Dont,
}

struct Program<'a> {
    code: &'a [u8],
    pos: usize,
}

impl<'a> Program<'a> {
    fn parse(code: &'a str) -> Self {
        Program {
            code: code.as_bytes(),
            pos: 0,
        }
    }

    fn sum_products(self) -> u32 {
        self.map(|instruction| match instruction {
            Instruction::Mul(x, y) => x * y,
            Instruction::Do | Instruction::Dont => 0,
        })
        .sum()
    }

    fn sum_enabled_products(self) -> u32 {
        let mut enabled = true;
        let mut total = 0;
        for instruction in self {
            match instruction {
                Instruction::Do => enabled = true,
                Instruction::Dont => enabled = false,
                Instruction::Mul(x, y) if enabled => total += x * y,
                Instruction::Mul(..) => {}
            }
        }
        total
    }

    fn number(bytes: &[u8]) -> Option<(u32, &[u8])> {
        let digits = bytes
            .iter()
            .take(3)
            .take_while(|byte| byte.is_ascii_digit())
            .count();
        if digits == 0 {
            return None;
        }
        let value = bytes[..digits]
            .iter()
            .fold(0, |value, &digit| value * 10 + u32::from(digit - b'0'));
        Some((value, &bytes[digits..]))
    }

    fn mul(rest: &[u8]) -> Option<(Instruction, usize)> {
        let args = rest.strip_prefix(b"mul(")?;
        let (x, args) = Self::number(args)?;
        let args = args.strip_prefix(b",")?;
        let (y, args) = Self::number(args)?;
        let args = args.strip_prefix(b")")?;
        Some((Instruction::Mul(x, y), rest.len() - args.len()))
    }
}

impl Iterator for Program<'_> {
    type Item = Instruction;

    fn next(&mut self) -> Option<Instruction> {
        while self.pos < self.code.len() {
            let rest = &self.code[self.pos..];
            let found = if rest.starts_with(b"do()") {
                Some((Instruction::Do, 4))
            } else if rest.starts_with(b"don't()") {
                Some((Instruction::Dont, 7))
            } else {
                Self::mul(rest)
            };
            match found {
                Some((instruction, len)) => {
                    self.pos += len;
                    return Some(instruction);
                }
                None => self.pos += 1,
            }
        }
        None
    }
}

fn part1(input: &str) -> u32 {
    Program::parse(input).sum_products()
}

fn part2(input: &str) -> u32 {
    Program::parse(input).sum_enabled_products()
}

fn main() {
    println!("Part 1 test 1: {}", part1(TEST_INPUT_1));
    println!("Part 1 test 2: {}", part1(TEST_INPUT_2));

    println!("Part 2 test 1: {}", part2(TEST_INPUT_1));
    println!("Part 2 test 2: {}", part2(TEST_INPUT_2));
    println!("Part 2 test 3: {}", part2(TEST_INPUT_3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1_part1() {
        assert_eq!(part1(TEST_INPUT_1), 161);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 174_103_751);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 161);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 100_411_201);
    }

    #[test]
    fn test3_part2() {
        assert_eq!(part2(TEST_INPUT_3), 48);
    }
}
