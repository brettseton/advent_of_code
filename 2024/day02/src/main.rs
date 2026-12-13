const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

struct Report {
    levels: Vec<i32>,
}

impl Report {
    fn new(levels: Vec<i32>) -> Self {
        Report { levels }
    }

    fn is_safe(&self) -> bool {
        if self.levels.len() < 2 {
            return true;
        }

        let mut increasing = None;

        for window in self.levels.windows(2) {
            let diff = window[1] - window[0];

            if diff.abs() < 1 || diff.abs() > 3 {
                return false;
            }

            match increasing {
                None => {
                    increasing = Some(diff > 0);
                }
                Some(should_increase) => {
                    if (diff > 0) != should_increase {
                        return false;
                    }
                }
            }
        }

        true
    }

    fn can_be_made_safe(&self) -> bool {
        if self.is_safe() {
            return true;
        }

        for i in 0..self.levels.len() {
            let mut modified = self.levels.clone();
            modified.remove(i);
            let modified_report = Report::new(modified);
            if modified_report.is_safe() {
                return true;
            }
        }

        false
    }
}

struct ReportAnalyzer {
    reports: Vec<Report>,
}

impl ReportAnalyzer {
    fn parse(input: &str) -> Self {
        let reports = input
            .lines()
            .map(|line| {
                let levels = line
                    .split_whitespace()
                    .map(|n| n.parse::<i32>().expect("every level is an integer"))
                    .collect();
                Report::new(levels)
            })
            .collect();
        ReportAnalyzer { reports }
    }

    fn count_safe_reports(&self) -> usize {
        self.reports
            .iter()
            .filter(|report| report.is_safe())
            .count()
    }

    fn count_potentially_safe_reports(&self) -> usize {
        self.reports
            .iter()
            .filter(|report| report.can_be_made_safe())
            .count()
    }
}

fn part1(input: &str) -> usize {
    ReportAnalyzer::parse(input).count_safe_reports()
}

fn part2(input: &str) -> usize {
    ReportAnalyzer::parse(input).count_potentially_safe_reports()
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
        assert_eq!(part1(TEST_INPUT_1), 2);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 326);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 4);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 381);
    }
}
