use std::cmp::Ordering;

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

#[derive(PartialEq, Eq, Clone)]
enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    fn to_usize(&self) -> usize {
        match self {
            Self::North => 0,
            Self::East => 1,
            Self::South => 2,
            Self::West => 3,
        }
    }

    fn get_delta(&self) -> (isize, isize) {
        match self {
            Self::North => (0, -1),
            Self::East => (1, 0),
            Self::South => (0, 1),
            Self::West => (-1, 0),
        }
    }

    fn new(str: &str) -> Direction {
        match str.chars().nth(0) {
            Some('U') => Direction::North,
            Some('R') => Direction::East,
            Some('D') => Direction::South,
            Some('L') => Direction::West,

            Some('0') => Direction::East,
            Some('1') => Direction::South,
            Some('2') => Direction::West,
            Some('3') => Direction::North,
            _ => panic!(),
        }
    }
}

impl Ord for Direction {
    fn cmp(&self, other: &Self) -> Ordering {
        self.to_usize().cmp(&other.to_usize())
    }
}

impl PartialOrd for Direction {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Clone, Eq, PartialEq)]
struct DigStep {
    traveling: Direction,
    steps: usize,
}

#[derive(Clone, Copy)]
enum Encoding {
    Plain,
    Hex,
}

struct DigPlan {
    dig_plan: Vec<DigStep>,
}

impl DigPlan {
    fn parse(input: &str, encoding: Encoding) -> Self {
        let dig_plan = input
            .lines()
            .map(|line| {
                let mut split = line.split_whitespace();
                match encoding {
                    Encoding::Plain => {
                        let traveling = Direction::new(split.next().unwrap());
                        let steps = split.next().unwrap().parse::<usize>().unwrap();
                        DigStep { traveling, steps }
                    }
                    Encoding::Hex => {
                        let hex_color = split
                            .nth(2)
                            .unwrap()
                            .trim_start_matches('(')
                            .trim_end_matches(')');
                        DigStep {
                            traveling: Direction::new(&hex_color[6..=6]),
                            steps: usize::from_str_radix(&hex_color[1..=5], 16).unwrap(),
                        }
                    }
                }
            })
            .collect();

        Self { dig_plan }
    }

    fn get_dig_area(&self) -> usize {
        let mut area = 0;
        let mut boundary: isize = 0;

        let mut current_x = 0;
        let mut current_y = 0;
        let mut previous_x = 0;
        let mut previous_y = 0;

        for step in self.dig_plan.iter() {
            let (dx, dy) = step.traveling.get_delta();
            current_x += dx * step.steps as isize;
            current_y += dy * step.steps as isize;
            boundary += step.steps as isize;
            area += (previous_y + current_y) * (previous_x - current_x);
            previous_x = current_x;
            previous_y = current_y;
        }

        // Pick's theorem https://en.wikipedia.org/wiki/Pick%27s_theorem
        ((boundary + area) / 2) as usize + 1
    }
}

fn part1(input: &str) -> usize {
    DigPlan::parse(input, Encoding::Plain).get_dig_area()
}

fn part2(input: &str) -> usize {
    DigPlan::parse(input, Encoding::Hex).get_dig_area()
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
        assert_eq!(part1(TEST_INPUT_1), 62);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 50465);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 952408144115);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 82712746433310);
    }
}
