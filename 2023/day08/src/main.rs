use std::collections::HashMap;

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");
const TEST_INPUT_3: &str = include_str!("../input/test3.txt");

struct Network {
    instructions: String,
    nodes: HashMap<String, (String, String)>,
}

impl Network {
    fn lcm(a: usize, b: usize) -> usize {
        let (mut x, mut y) = (a, b);
        while y != 0 {
            (x, y) = (y, x % y);
        }
        a / x * b
    }

    fn parse(input: &str) -> Self {
        let instructions = input.lines().next().expect("file needs data").to_string();
        let mut nodes = HashMap::new();

        for line in input.lines().skip(2) {
            if let [node, map] = &line.split('=').map(String::from).collect::<Vec<String>>()[..]
                && let [left, right] =
                    &map.split(',').map(String::from).collect::<Vec<String>>()[..]
            {
                nodes.insert(
                    node.trim().to_string(),
                    (left[2..=4].to_string(), right[1..=3].to_string()),
                );
            }
        }
        Self {
            instructions,
            nodes,
        }
    }

    fn step_count(&self, start: &str, end: &str) -> usize {
        self.get_path(start, end).len() - 1
    }

    fn get_path(&self, start: &str, end: &str) -> Vec<String> {
        let mut path = vec![start.to_string()];
        let mut current = start;

        let mut direction = self.instructions.chars().cycle();

        while current != end {
            let next_direction = direction.next().expect("direction not empty");
            let (left, right) = match self.nodes.get(current) {
                Some((left, right)) => (left, right),
                None => break,
            };

            current = match next_direction {
                'L' => left,
                'R' => right,
                _ => panic!("path must continue"),
            };
            path.push(current.to_string());
        }

        path
    }

    fn ghost_path_length(&self) -> usize {
        let current_paths: Vec<String> = self
            .nodes
            .keys()
            .filter(|x| x.ends_with('A'))
            .map(String::from)
            .collect();

        let mut lcm = 1;

        for path in current_paths {
            let mut current: &str = &path;
            let mut direction = self.instructions.chars().cycle();
            let mut step_count = 0;
            while !current.ends_with('Z') {
                let next_direction = direction.next().expect("direction not empty");
                let (left, right) = match self.nodes.get(current) {
                    Some((left, right)) => (left, right),
                    None => panic!("path must exist"),
                };

                current = match next_direction {
                    'L' => left,
                    'R' => right,
                    _ => panic!("path must continue"),
                };
                step_count += 1;
            }
            lcm = Self::lcm(lcm, step_count);
        }

        lcm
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
        assert_eq!(part2(TEST_INPUT_2), 10151663816849);
    }

    #[test]
    fn test3_part2() {
        assert_eq!(part2(TEST_INPUT_3), 6);
    }
}
