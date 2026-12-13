const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

#[derive(Debug, Clone, Copy, PartialEq)]
enum Operation {
    Add,
    Multiply,
}

impl Operation {
    fn apply(self, numbers: impl Iterator<Item = i64>) -> i64 {
        match self {
            Operation::Add => numbers.sum(),
            Operation::Multiply => numbers.product(),
        }
    }
}

trait NumberParser {
    fn extract_numbers<'a>(
        &self,
        rows: &'a [&'a [u8]],
        start: usize,
        end: usize,
    ) -> impl Iterator<Item = i64> + 'a;
}

#[derive(Clone, Copy)]
struct RowParser;
impl NumberParser for RowParser {
    fn extract_numbers<'a>(
        &self,
        rows: &'a [&'a [u8]],
        start: usize,
        end: usize,
    ) -> impl Iterator<Item = i64> + 'a {
        rows.iter().filter_map(move |row| {
            let cells = row.get(start..end.min(row.len())).unwrap_or(&[]);
            std::str::from_utf8(cells).ok()?.trim().parse().ok()
        })
    }
}

#[derive(Clone, Copy)]
struct ColumnParser;
impl NumberParser for ColumnParser {
    fn extract_numbers<'a>(
        &self,
        rows: &'a [&'a [u8]],
        start: usize,
        end: usize,
    ) -> impl Iterator<Item = i64> + 'a {
        (start..end).rev().filter_map(move |x| {
            rows.iter()
                .filter_map(|row| row.get(x).filter(|c| c.is_ascii_digit()))
                .fold(None, |number, &c| {
                    Some(number.unwrap_or(0) * 10 + i64::from(c - b'0'))
                })
        })
    }
}

struct Problem {
    start: usize,
    end: usize,
    op: Operation,
}

struct Worksheet<'a> {
    rows: Vec<&'a [u8]>,
    problems: Vec<Problem>,
}

impl<'a> Worksheet<'a> {
    fn parse(input: &'a str) -> Self {
        let rows: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
        let max_len = rows.iter().map(|r| r.len()).max().unwrap_or(0);
        let mut problems: Vec<Problem> = Vec::new();

        for (i, &c) in rows.last().copied().unwrap_or(&[]).iter().enumerate() {
            let op = match c {
                b'+' => Operation::Add,
                b'*' => Operation::Multiply,
                _ => continue,
            };
            if let Some(previous) = problems.last_mut() {
                previous.end = i;
            } else if i != 0 {
                break;
            }
            problems.push(Problem {
                start: i,
                end: max_len,
                op,
            });
        }

        Self { rows, problems }
    }

    fn solve<P: NumberParser>(&self, parser: &P) -> i64 {
        self.problems
            .iter()
            .map(|p| {
                p.op.apply(parser.extract_numbers(&self.rows, p.start, p.end))
            })
            .sum()
    }
}

fn part1(input: &str) -> i64 {
    Worksheet::parse(input).solve(&RowParser)
}

fn part2(input: &str) -> i64 {
    Worksheet::parse(input).solve(&ColumnParser)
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
        assert_eq!(part1(TEST_INPUT_1), 4_277_556);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 7_229_350_537_438);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 3_263_827);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 11_479_269_003_550);
    }
}
