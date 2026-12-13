const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

struct LocationLists {
    left: Vec<i32>,
    right: Vec<i32>,
}

impl LocationLists {
    fn parse(input: &str) -> Self {
        let mut left = Vec::new();
        let mut right = Vec::new();

        for line in input.lines() {
            let mut numbers = line
                .split_whitespace()
                .map(|n| n.parse::<i32>().expect("every token is an integer"));

            left.push(numbers.next().expect("every line has a left number"));
            right.push(numbers.next().expect("every line has a right number"));
        }

        Self { left, right }
    }

    fn total_distance(mut self) -> i32 {
        self.left.sort_unstable();
        self.right.sort_unstable();

        self.left
            .iter()
            .zip(self.right.iter())
            .map(|(a, b)| (a - b).abs())
            .sum()
    }

    fn similarity_score(&self) -> i32 {
        self.left
            .iter()
            .map(|&num| {
                let count = i32::try_from(self.right.iter().filter(|&&x| x == num).count())
                    .expect("value fits in i32");
                num * count
            })
            .sum()
    }
}

fn part1(input: &str) -> i32 {
    LocationLists::parse(input).total_distance()
}

fn part2(input: &str) -> i32 {
    LocationLists::parse(input).similarity_score()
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
        assert_eq!(part1(TEST_INPUT_1), 11);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 2_086_478);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 31);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 24_941_624);
    }
}
