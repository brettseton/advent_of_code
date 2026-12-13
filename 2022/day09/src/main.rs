use std::collections::HashSet;

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");
const TEST_INPUT_3: &str = include_str!("../input/test3.txt");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
struct Point {
    x: i32,
    y: i32,
}

impl Point {
    fn move_in(&mut self, dir: Direction) {
        match dir {
            Direction::Up => self.y += 1,
            Direction::Down => self.y -= 1,
            Direction::Left => self.x -= 1,
            Direction::Right => self.x += 1,
        }
    }
}

trait FollowStrategy {
    fn follow(&self, leader: Point, follower: &mut Point);
}

struct StandardFollowStrategy;

impl FollowStrategy for StandardFollowStrategy {
    fn follow(&self, leader: Point, follower: &mut Point) {
        let dx = leader.x - follower.x;
        let dy = leader.y - follower.y;

        if dx.abs() > 1 || dy.abs() > 1 {
            follower.x += dx.signum();
            follower.y += dy.signum();
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn parse(s: &str) -> Self {
        match s {
            "U" => Direction::Up,
            "D" => Direction::Down,
            "L" => Direction::Left,
            "R" => Direction::Right,
            _ => panic!("Invalid direction: {s}"),
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Instruction {
    direction: Direction,
    steps: usize,
}

impl Instruction {
    fn parse(line: &str) -> Self {
        let mut parts = line.split_whitespace();
        let direction = Direction::parse(parts.next().expect("Missing direction"));
        let steps_str = parts.next().expect("Missing steps");
        let steps = steps_str
            .parse()
            .unwrap_or_else(|_| panic!("Invalid step count: {steps_str}"));
        Instruction { direction, steps }
    }
}

struct Rope<'a, S: FollowStrategy> {
    knots: Vec<Point>,
    instructions: &'a [Instruction],
    strategy: S,
}

impl Rope<'static, StandardFollowStrategy> {
    fn new(num_knots: usize) -> Self {
        Self {
            knots: vec![Point::default(); num_knots],
            instructions: &[],
            strategy: StandardFollowStrategy,
        }
    }
}

impl<'a, S: FollowStrategy> Rope<'a, S> {
    fn add_instructions(self, instructions: &'a [Instruction]) -> Self {
        Self {
            knots: self.knots,
            instructions,
            strategy: self.strategy,
        }
    }

    fn simulate(&mut self) -> i32 {
        assert!(!self.knots.is_empty(), "Rope must have at least one knot");

        let mut visited = HashSet::new();
        let tail_idx = self.knots.len() - 1;
        visited.insert(self.knots[tail_idx]);

        for instruction in self.instructions {
            for _ in 0..instruction.steps {
                self.knots[0].move_in(instruction.direction);

                for i in 1..self.knots.len() {
                    let leader = self.knots[i - 1];
                    self.strategy.follow(leader, &mut self.knots[i]);
                }
                visited.insert(self.knots[tail_idx]);
            }
        }

        i32::try_from(visited.len()).expect("visited count fits in i32")
    }
}

struct Moves(Vec<Instruction>);

impl Moves {
    fn parse(input: &str) -> Self {
        Self(
            input
                .lines()
                .filter(|line| !line.is_empty())
                .map(Instruction::parse)
                .collect(),
        )
    }

    fn tail_positions(&self, num_knots: usize) -> i32 {
        Rope::new(num_knots).add_instructions(&self.0).simulate()
    }
}

fn part1(input: &str) -> i32 {
    Moves::parse(input).tail_positions(2)
}

fn part2(input: &str) -> i32 {
    Moves::parse(input).tail_positions(10)
}

fn main() {
    println!("Part 1 test 1: {}", part1(TEST_INPUT_1));
    println!("Part 1 test 2: {}", part1(TEST_INPUT_2));
    println!("Part 1 test 3: {}", part1(TEST_INPUT_3));

    println!("Part 2 test 1: {}", part2(TEST_INPUT_1));
    println!("Part 2 test 2: {}", part2(TEST_INPUT_2));
    println!("Part 2 test 3: {}", part2(TEST_INPUT_3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1_part1() {
        assert_eq!(part1(TEST_INPUT_1), 13);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 6081);
    }

    #[test]
    fn test3_part1() {
        assert_eq!(part1(TEST_INPUT_3), 88);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 1);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 2487);
    }

    #[test]
    fn test3_part2() {
        assert_eq!(part2(TEST_INPUT_3), 36);
    }
}
