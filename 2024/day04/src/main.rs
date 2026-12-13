const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const DIRECTIONS: [(i32, i32); 8] = [
    (0, 1),
    (1, 0),
    (1, 1),
    (-1, 1),
    (0, -1),
    (-1, 0),
    (-1, -1),
    (1, -1),
];

const X_PATTERNS: [[(i32, i32, char); 4]; 4] = [
    [(-1, -1, 'M'), (1, 1, 'S'), (1, -1, 'M'), (-1, 1, 'S')],
    [(-1, -1, 'M'), (1, 1, 'S'), (1, -1, 'S'), (-1, 1, 'M')],
    [(-1, -1, 'S'), (1, 1, 'M'), (1, -1, 'M'), (-1, 1, 'S')],
    [(-1, -1, 'S'), (1, 1, 'M'), (1, -1, 'S'), (-1, 1, 'M')],
];

struct WordSearch {
    grid: Vec<Vec<char>>,
}

impl WordSearch {
    fn parse(input: &str) -> Self {
        Self {
            grid: input.lines().map(|line| line.chars().collect()).collect(),
        }
    }

    fn check_direction(&self, row: i32, col: i32, dx: i32, dy: i32) -> bool {
        let target = "XMAS".chars().collect::<Vec<char>>();
        let rows = self.grid.len() as i32;
        let cols = self.grid[0].len() as i32;

        for i in 0..4 {
            let new_row = row + i * dy;
            let new_col = col + i * dx;

            if new_row < 0 || new_row >= rows || new_col < 0 || new_col >= cols {
                return false;
            }

            if self.grid[new_row as usize][new_col as usize] != target[i as usize] {
                return false;
            }
        }
        true
    }

    fn check_xmas(&self, row: i32, col: i32) -> bool {
        let rows = self.grid.len() as i32;
        let cols = self.grid[0].len() as i32;

        if row < 1 || row >= rows - 1 || col < 1 || col >= cols - 1 {
            return false;
        }

        if self.grid[row as usize][col as usize] != 'A' {
            return false;
        }

        for pattern in X_PATTERNS.iter() {
            let mut valid = true;
            for &(dy, dx, expected) in pattern {
                let new_row = row + dy;
                let new_col = col + dx;
                if self.grid[new_row as usize][new_col as usize] != expected {
                    valid = false;
                    break;
                }
            }
            if valid {
                return true;
            }
        }
        false
    }

    fn count_xmas_words(&self) -> i32 {
        let mut count = 0;

        for row in 0..self.grid.len() {
            for col in 0..self.grid[0].len() {
                for &(dy, dx) in &DIRECTIONS {
                    if self.check_direction(row as i32, col as i32, dx, dy) {
                        count += 1;
                    }
                }
            }
        }
        count
    }

    fn count_x_mas(&self) -> i32 {
        let mut count = 0;

        for row in 1..self.grid.len() - 1 {
            for col in 1..self.grid[0].len() - 1 {
                if self.check_xmas(row as i32, col as i32) {
                    count += 1;
                }
            }
        }
        count
    }
}

fn part1(input: &str) -> i32 {
    WordSearch::parse(input).count_xmas_words()
}

fn part2(input: &str) -> i32 {
    WordSearch::parse(input).count_x_mas()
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
        assert_eq!(part1(TEST_INPUT_1), 18);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 2603);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 9);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 1965);
    }
}
