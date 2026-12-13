const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

struct Oasis<'a>(&'a str);

impl<'a> Oasis<'a> {
    fn parse(input: &'a str) -> Self {
        Self(input)
    }

    fn predictions(&self) -> i32 {
        self.extrapolate(Self::prediction)
    }

    fn left_predictions(&self) -> i32 {
        self.extrapolate(Self::left_prediction)
    }

    fn extrapolate(&self, predict: fn(&mut Vec<i32>) -> i32) -> i32 {
        let mut report = Vec::new();
        self.0
            .lines()
            .map(|line| {
                report.clear();
                report.extend(
                    line.split_whitespace()
                        .map(|x| x.parse::<i32>().expect("not an int?")),
                );
                predict(&mut report)
            })
            .sum()
    }

    fn difference(report: &mut Vec<i32>) {
        for i in 1..report.len() {
            report[i - 1] = report[i] - report[i - 1];
        }
        report.pop();
    }

    fn prediction(report: &mut Vec<i32>) -> i32 {
        let mut total = *report.last().expect("has elements");
        while report.iter().any(|x| *x != 0) {
            Self::difference(report);
            total += report.last().expect("line exists");
        }
        total
    }

    fn left_prediction(report: &mut Vec<i32>) -> i32 {
        let mut total = *report.first().expect("has elements");
        let mut sign = -1;
        while report.iter().any(|x| *x != 0) {
            Self::difference(report);
            total += sign * report.first().expect("line exists");
            sign = -sign;
        }
        total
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
        assert_eq!(part1(TEST_INPUT_2), 2_038_472_161);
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
