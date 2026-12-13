use std::collections::HashMap;

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

struct Manifold {
    grid: Vec<Vec<char>>,
    start_col: usize,
}

impl Manifold {
    fn parse(input: &str) -> Self {
        let grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
        let start_col = grid
            .iter()
            .filter_map(|line| line.iter().position(|&ch| ch == 'S'))
            .next_back()
            .unwrap_or(0);
        Self { grid, start_col }
    }

    fn split_count(&self) -> i32 {
        let mut active_beams = vec![self.start_col];
        let mut split_count = 0;

        for row_data in self.grid.iter().skip(1) {
            let mut new_beams = Vec::new();

            for &col in &active_beams {
                if col < row_data.len() {
                    match row_data[col] {
                        '.' => {
                            new_beams.push(col);
                        }
                        '^' => {
                            split_count += 1;
                            if col > 0 {
                                new_beams.push(col - 1);
                            }
                            if col < row_data.len() - 1 {
                                new_beams.push(col + 1);
                            }
                        }
                        _ => {}
                    }
                }
            }

            new_beams.sort_unstable();
            new_beams.dedup();
            active_beams = new_beams;
        }

        split_count
    }

    fn timeline_count(&self) -> i64 {
        let mut timeline_counts: HashMap<usize, i64> = HashMap::new();
        timeline_counts.insert(self.start_col, 1);

        for row_data in self.grid.iter().skip(1) {
            let mut new_counts: HashMap<usize, i64> = HashMap::new();

            for (&col, &count) in &timeline_counts {
                if col < row_data.len() {
                    match row_data[col] {
                        '.' => {
                            *new_counts.entry(col).or_insert(0) += count;
                        }
                        '^' => {
                            if col > 0 {
                                *new_counts.entry(col - 1).or_insert(0) += count;
                            }
                            if col < row_data.len() - 1 {
                                *new_counts.entry(col + 1).or_insert(0) += count;
                            }
                        }
                        _ => {}
                    }
                }
            }

            timeline_counts = new_counts;
        }

        timeline_counts.values().sum::<i64>()
    }
}

fn part1(input: &str) -> i32 {
    Manifold::parse(input).split_count()
}

fn part2(input: &str) -> i64 {
    Manifold::parse(input).timeline_count()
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
        assert_eq!(part1(TEST_INPUT_1), 21);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 1541);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 40);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 80_158_285_728_929);
    }
}
