const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

struct Oasis(Vec<Vec<i32>>);

impl Oasis {
    fn parse(input: &str) -> Self {
        Self(
            input
                .lines()
                .map(|line| {
                    line.split_whitespace()
                        .map(|x| x.parse::<i32>().expect("not an int?"))
                        .collect()
                })
                .collect(),
        )
    }

    fn predictions(&self) -> i32 {
        self.0.iter().map(|report| Self::prediction(report)).sum()
    }

    fn left_predictions(&self) -> i32 {
        self.0
            .iter()
            .map(|report| Self::left_prediction(report))
            .sum()
    }

    fn prediction(report: &[i32]) -> i32 {
        let pyramid = Self::pyramid(report);
        let sum: i32 = pyramid
            .iter()
            .map(|x| x.last().expect("has elements"))
            .sum();
        report.last().expect("has elements") + sum
    }

    fn left_prediction(report: &[i32]) -> i32 {
        let pyramid = Self::pyramid(report);
        let sum = pyramid
            .iter()
            .rev()
            .fold(0, |acc, e| e.first().expect("has element") - acc);
        report.first().expect("has elements") - sum
    }

    fn pyramid(report: &[i32]) -> Vec<Vec<i32>> {
        let mut pyramid: Vec<Vec<i32>> = Vec::new();

        let mut current_line: &[i32] = report;

        while !current_line.iter().all(|x| *x == 0) {
            let mut line = Vec::new();
            for window in current_line.windows(2) {
                let left = window[0];
                let right = window[1];
                line.push(right - left);
            }
            pyramid.push(line.clone());
            current_line = pyramid.last().expect("line exists");
        }

        pyramid
    }
}

fn part1(input: &str) -> i32 {
    Oasis::parse(input).predictions()
}

fn part2(input: &str) -> i32 {
    Oasis::parse(input).left_predictions()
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
        assert_eq!(part1(TEST_INPUT_1), 114);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 2038472161);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 2);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 1091);
    }
}
