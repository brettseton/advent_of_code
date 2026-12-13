const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const UNREADABLE: u8 = b'?';

struct Barcode<'a>(&'a [u8]);

struct Document(Vec<u8>);

impl Document {
    fn parse(input: &str) -> Self {
        Self(input.lines().flat_map(str::bytes).collect())
    }

    fn min_instructions(&self) -> usize {
        Barcode(&self.0).min_instructions()
    }
}

impl Barcode<'_> {
    fn min_instructions(&self) -> usize {
        let len = self.0.len();
        (1..len).find(|&length| self.fits(length)).unwrap_or(len)
    }

    fn fits(&self, length: usize) -> bool {
        (0..length).all(|start| {
            let mut readable = self.0[start..]
                .iter()
                .step_by(length)
                .filter(|&&cell| cell != UNREADABLE);
            readable
                .next()
                .is_none_or(|first| readable.all(|cell| cell == first))
        })
    }
}

fn part1(input: &str) -> usize {
    input
        .lines()
        .map(|line| Barcode(line.as_bytes()).min_instructions())
        .sum()
}

fn part2(input: &str) -> usize {
    Document::parse(input).min_instructions()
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
        assert_eq!(part1(TEST_INPUT_1), 16);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 8066);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 29);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 1959);
    }
}
