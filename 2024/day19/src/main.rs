const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const COLORS: usize = 5;
const NO_NODE: u32 = 0;

struct Towels<'a> {
    children: Vec<[u32; COLORS]>,
    terminal: Vec<bool>,
    designs: Vec<&'a str>,
}

impl<'a> Towels<'a> {
    fn color(byte: u8) -> usize {
        match byte {
            b'w' => 0,
            b'u' => 1,
            b'b' => 2,
            b'r' => 3,
            b'g' => 4,
            _ => panic!("unknown color"),
        }
    }

    fn parse(input: &'a str) -> Self {
        let mut lines = input.lines();
        let mut towels = Towels {
            children: vec![[NO_NODE; COLORS]],
            terminal: vec![false],
            designs: Vec::new(),
        };
        for pattern in lines
            .next()
            .expect("input starts with the towel patterns")
            .split(", ")
        {
            towels.insert(pattern.as_bytes());
        }
        towels.designs = lines.skip(1).collect();
        towels
    }

    fn insert(&mut self, pattern: &[u8]) {
        let mut node = 0;
        for &byte in pattern {
            let color = Self::color(byte);
            if self.children[node][color] == NO_NODE {
                self.children.push([NO_NODE; COLORS]);
                self.terminal.push(false);
                self.children[node][color] =
                    u32::try_from(self.children.len() - 1).expect("node count fits in u32");
            }
            node = self.children[node][color] as usize;
        }
        self.terminal[node] = true;
    }

    fn count_ways(&self, design: &str, ways: &mut Vec<u64>) -> u64 {
        let design = design.as_bytes();
        ways.clear();
        ways.resize(design.len() + 1, 0);
        ways[0] = 1;
        for start in 0..design.len() {
            let here = ways[start];
            if here == 0 {
                continue;
            }
            let mut node = 0;
            for (offset, &byte) in design[start..].iter().enumerate() {
                node = self.children[node][Self::color(byte)] as usize;
                if node == NO_NODE as usize {
                    break;
                }
                if self.terminal[node] {
                    ways[start + offset + 1] += here;
                }
            }
        }
        ways[design.len()]
    }

    fn possible_designs(&self) -> i32 {
        let mut ways = Vec::new();
        i32::try_from(
            self.designs
                .iter()
                .filter(|design| self.count_ways(design, &mut ways) > 0)
                .count(),
        )
        .expect("design count fits in i32")
    }

    fn total_ways(&self) -> u64 {
        let mut ways = Vec::new();
        self.designs
            .iter()
            .map(|design| self.count_ways(design, &mut ways))
            .sum()
    }
}

fn part1(input: &str) -> i32 {
    Towels::parse(input).possible_designs()
}

fn part2(input: &str) -> u64 {
    Towels::parse(input).total_ways()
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
        assert_eq!(part1(TEST_INPUT_1), 6);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 306);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 16);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 604_622_004_681_855);
    }
}
