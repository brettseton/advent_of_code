const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const DIAL_START: i64 = 50;
const DIAL_CIRCUMFERENCE: i64 = 100;

#[derive(Clone, Copy)]
enum Direction {
    Left,
    Right,
}

#[derive(Clone, Copy)]
struct Instruction {
    direction: Direction,
    distance: i64,
}

impl Instruction {
    fn parse(line: &str) -> Self {
        let (direction, distance) = line.split_at(1);
        let direction = match direction {
            "L" => Direction::Left,
            "R" => Direction::Right,
            _ => panic!("unknown direction in {line:?}"),
        };
        let distance = distance
            .parse()
            .unwrap_or_else(|_| panic!("invalid distance in {line:?}"));
        Self {
            direction,
            distance,
        }
    }
}

struct Safe(Vec<Instruction>);

impl Safe {
    fn parse(input: &str) -> Self {
        Self(
            input
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(Instruction::parse)
                .collect(),
        )
    }

    fn zero_stops(&self) -> i32 {
        let mut position = DIAL_START;
        let mut stops = 0;
        for instruction in &self.0 {
            position = Self::target(position, instruction).rem_euclid(DIAL_CIRCUMFERENCE);
            if position == 0 {
                stops += 1;
            }
        }
        stops
    }

    fn zero_crossings(&self) -> i32 {
        let mut position = DIAL_START;
        let mut crossings = 0;
        for instruction in &self.0 {
            let target = Self::target(position, instruction);
            let crossed = match instruction.direction {
                Direction::Left => {
                    (position - 1).div_euclid(DIAL_CIRCUMFERENCE)
                        - (target - 1).div_euclid(DIAL_CIRCUMFERENCE)
                }
                Direction::Right => {
                    target.div_euclid(DIAL_CIRCUMFERENCE) - position.div_euclid(DIAL_CIRCUMFERENCE)
                }
            };
            crossings += i32::try_from(crossed).expect("crossings per instruction fit in i32");
            position = target.rem_euclid(DIAL_CIRCUMFERENCE);
        }
        crossings
    }

    fn target(position: i64, instruction: &Instruction) -> i64 {
        match instruction.direction {
            Direction::Left => position - instruction.distance,
            Direction::Right => position + instruction.distance,
        }
    }
}

fn part1(input: &str) -> i32 {
    Safe::parse(input).zero_stops()
}

fn part2(input: &str) -> i32 {
    Safe::parse(input).zero_crossings()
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
        assert_eq!(part1(TEST_INPUT_1), 3);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 1132);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 6);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 6623);
    }
}
