const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");
const TEST_INPUT_3: &str = include_str!("../input/test3.txt");

struct Network<'a> {
    instructions: &'a [u8],
    next: Vec<[usize; 2]>,
    starts: Vec<usize>,
}

impl<'a> Network<'a> {
    const BASE: usize = 43;
    const ABSENT: usize = usize::MAX;

    fn lcm(a: usize, b: usize) -> usize {
        let (mut x, mut y) = (a, b);
        while y != 0 {
            (x, y) = (y, x % y);
        }
        a / x * b
    }

    fn id(name: &[u8]) -> usize {
        name[..3]
            .iter()
            .fold(0, |id, c| id * Self::BASE + usize::from(c - b'0'))
    }

    fn ends_with(id: usize, letter: u8) -> bool {
        id % Self::BASE == usize::from(letter - b'0')
    }

    fn parse(input: &'a str) -> Self {
        let instructions = input.lines().next().expect("file needs data").as_bytes();
        let mut next = vec![[Self::ABSENT; 2]; Self::BASE.pow(3)];
        let mut starts = Vec::new();

        for line in input.lines().skip(2).map(str::as_bytes) {
            if line.len() >= 15 {
                let node = Self::id(line);
                next[node] = [Self::id(&line[7..]), Self::id(&line[12..])];
                if Self::ends_with(node, b'A') {
                    starts.push(node);
                }
            }
        }
        Self {
            instructions,
            next,
            starts,
        }
    }

    fn step_count(&self, start: &str, end: &str) -> usize {
        let end = Self::id(end.as_bytes());
        let mut current = Self::id(start.as_bytes());
        let mut steps = 0;
        for direction in self.instructions.iter().cycle() {
            if current == end {
                break;
            }
            let [left, right] = self.next[current];
            if left == Self::ABSENT {
                break;
            }
            current = match direction {
                b'L' => left,
                b'R' => right,
                _ => panic!("path must continue"),
            };
            steps += 1;
        }
        steps
    }

    fn ghost_path_length(&self) -> usize {
        self.starts.iter().fold(1, |lcm, &start| {
            let mut current = start;
            let mut step_count = 0;
            for direction in self.instructions.iter().cycle() {
                if Self::ends_with(current, b'Z') {
                    break;
                }
                let [left, right] = self.next[current];
                assert!(left != Self::ABSENT, "path must exist");
                current = match direction {
                    b'L' => left,
                    b'R' => right,
                    _ => panic!("path must continue"),
                };
                step_count += 1;
            }
            Self::lcm(lcm, step_count)
        })
    }
}

fn part1(input: &str) -> usize {
    Network::parse(input).step_count("AAA", "ZZZ")
}

fn part2(input: &str) -> usize {
    Network::parse(input).ghost_path_length()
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
        assert_eq!(part1(TEST_INPUT_1), 2);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 11911);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 2);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 10_151_663_816_849);
    }

    #[test]
    fn test3_part2() {
        assert_eq!(part2(TEST_INPUT_3), 6);
    }
}
