const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");
const TEST_INPUT_3: &str = include_str!("../input/test3.txt");
const TEST_INPUT_4: &str = include_str!("../input/test4.txt");
const TEST_INPUT_5: &str = include_str!("../input/test5.txt");

#[derive(Clone)]
struct Computer {
    register_a: u64,
    register_b: u64,
    register_c: u64,
    program: Vec<u64>,
}

impl Computer {
    fn parse(input: &str) -> Self {
        let mut lines = input.lines();

        let parse_register = |line: Option<&str>| -> Result<u64, &'static str> {
            line.and_then(|l| l.split_whitespace().nth(2))
                .and_then(|n| n.parse().ok())
                .ok_or("Failed to parse register value")
        };

        let register_a = parse_register(lines.next()).expect("Missing register A");
        let register_b = parse_register(lines.next()).expect("Missing register B");
        let register_c = parse_register(lines.next()).expect("Missing register C");

        lines.next();

        let program = lines
            .next()
            .and_then(|l| l.split_whitespace().nth(1))
            .ok_or("Missing program line")
            .and_then(|nums| {
                nums.split(',')
                    .map(|n| n.parse().ok())
                    .collect::<Option<Vec<u64>>>()
                    .ok_or("Invalid program number")
            })
            .expect("Failed to parse program");

        Self {
            register_a,
            register_b,
            register_c,
            program,
        }
    }

    fn run_program(&mut self) -> Vec<u64> {
        let mut output = Vec::new();
        let mut instruction_pointer = 0;

        while instruction_pointer < self.program.len() as u64 {
            let opcode =
                self.program[usize::try_from(instruction_pointer).expect("value fits in usize")];
            let literal_operand = self.program
                [usize::try_from(instruction_pointer).expect("value fits in usize") + 1];
            let combo_operand = match literal_operand {
                0..=3 => literal_operand,
                4 => self.register_a,
                5 => self.register_b,
                6 => self.register_c,
                _ => panic!("Invalid opcode: {opcode}"),
            };

            match opcode {
                0 => {
                    let denominator =
                        2_u64.pow(u32::try_from(combo_operand).expect("value fits in u32"));
                    self.register_a /= denominator;
                    instruction_pointer += 2;
                }
                1 => {
                    self.register_b ^= literal_operand;
                    instruction_pointer += 2;
                }
                2 => {
                    self.register_b = combo_operand % 8;
                    instruction_pointer += 2;
                }
                3 => {
                    if self.register_a != 0 {
                        instruction_pointer = literal_operand;
                    } else {
                        instruction_pointer += 2;
                    }
                }
                4 => {
                    self.register_b ^= self.register_c;
                    instruction_pointer += 2;
                }
                5 => {
                    output.push(combo_operand % 8);
                    instruction_pointer += 2;
                }
                6 => {
                    let denominator =
                        2_u64.pow(u32::try_from(combo_operand).expect("value fits in u32"));
                    self.register_b = self.register_a / denominator;
                    instruction_pointer += 2;
                }
                7 => {
                    let denominator =
                        2_u64.pow(u32::try_from(combo_operand).expect("value fits in u32"));
                    self.register_c = self.register_a / denominator;
                    instruction_pointer += 2;
                }
                _ => panic!("Invalid opcode: {opcode}"),
            }
        }

        output
    }

    fn output_string(&mut self) -> String {
        self.run_program()
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<String>>()
            .join(",")
    }

    fn lowest_self_replicating_a(&self) -> u64 {
        let mut x: u64;

        let mut new_a = vec![0; 1];
        while new_a.len() <= self.program.len() {
            x = 0;
            for j in &new_a {
                x <<= 3;
                x += j;
            }

            let mut altered_computer = self.clone();
            altered_computer.register_a = x;

            let out = altered_computer.run_program();
            if out.len() == new_a.len() && out[0] == self.program[self.program.len() - out.len()] {
                new_a.push(0);
            } else {
                let mut last_value = new_a
                    .last_mut()
                    .expect("the candidate digit list is never empty while searching");
                *last_value += 1;
                while *last_value == 8 {
                    new_a.pop();
                    if let Some(new_last) = new_a.last_mut() {
                        *new_last += 1;
                        last_value = new_last;
                    } else {
                        break;
                    }
                }
            }

            let mut altered_computer = self.clone();
            altered_computer.register_a = x;

            let out = altered_computer.run_program();
            if self.program.len() == out.len()
                && out.iter().enumerate().all(|(i, x)| self.program[i] == *x)
            {
                return x;
            }
        }

        0
    }
}

fn part1(input: &str) -> String {
    Computer::parse(input).output_string()
}

fn part2(input: &str) -> u64 {
    Computer::parse(input).lowest_self_replicating_a()
}

fn main() {
    println!("Part 1 test 1: {}", part1(TEST_INPUT_1));
    println!("Part 1 test 2: {}", part1(TEST_INPUT_2));
    println!("Part 1 test 3: {}", part1(TEST_INPUT_3));
    println!("Part 1 test 4: {}", part1(TEST_INPUT_4));

    println!("Part 2 test 5: {}", part2(TEST_INPUT_5));
    println!("Part 2 test 2: {}", part2(TEST_INPUT_2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1_part1() {
        assert_eq!(part1(TEST_INPUT_1), "4,6,3,5,6,3,5,2,1,0");
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), "6,2,7,2,3,1,6,0,5");
    }

    #[test]
    fn test3_part1() {
        assert_eq!(part1(TEST_INPUT_3), "0,1,2");
    }

    #[test]
    fn test4_part1() {
        assert_eq!(part1(TEST_INPUT_4), "4,2,5,6,7,7,7,7,3,1,0");
    }

    #[test]
    fn test5_part2() {
        assert_eq!(part2(TEST_INPUT_5), 117_440);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 236_548_287_712_877);
    }
}
