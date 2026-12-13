use std::collections::{HashSet, VecDeque};

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

struct TopoMap {
    grid: Vec<Vec<u32>>,
}

impl TopoMap {
    fn parse(input: &str) -> Self {
        let grid = input
            .lines()
            .map(|line| {
                line.chars()
                    .map(|c| c.to_digit(10).expect("map cells are digits"))
                    .collect()
            })
            .collect();
        Self { grid }
    }

    fn trailheads(&self) -> impl Iterator<Item = (usize, usize)> {
        self.grid.iter().enumerate().flat_map(|(row, cells)| {
            cells
                .iter()
                .enumerate()
                .filter(|&(_, &cell)| cell == 0)
                .map(move |(col, _)| (row, col))
        })
    }

    fn neighbors(&self, pos: (usize, usize)) -> Vec<(usize, usize)> {
        let (row, col) = pos;
        let height = self.grid.len();
        let width = self.grid[0].len();
        let mut neighbors = Vec::new();

        if row > 0 {
            neighbors.push((row - 1, col));
        }
        if row < height - 1 {
            neighbors.push((row + 1, col));
        }
        if col > 0 {
            neighbors.push((row, col - 1));
        }
        if col < width - 1 {
            neighbors.push((row, col + 1));
        }

        neighbors
    }

    fn count_reachable_nines(&self, start: (usize, usize)) -> usize {
        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();
        let mut reachable_nines = HashSet::new();

        queue.push_back((start, 0));
        visited.insert(start);

        while let Some(((row, col), current_height)) = queue.pop_front() {
            if self.grid[row][col] == 9 {
                reachable_nines.insert((row, col));
                continue;
            }

            for (next_row, next_col) in self.neighbors((row, col)) {
                let next_height = self.grid[next_row][next_col];

                if next_height == current_height + 1 && !visited.contains(&(next_row, next_col)) {
                    queue.push_back(((next_row, next_col), next_height));
                    visited.insert((next_row, next_col));
                }
            }
        }

        reachable_nines.len()
    }

    fn count_paths(
        &self,
        pos: (usize, usize),
        current_height: u32,
        visited: &mut HashSet<(usize, usize)>,
    ) -> usize {
        let (row, col) = pos;

        if self.grid[row][col] == 9 {
            return 1;
        }

        let mut total_paths = 0;

        for (next_row, next_col) in self.neighbors(pos) {
            let next_height = self.grid[next_row][next_col];

            if next_height == current_height + 1 && !visited.contains(&(next_row, next_col)) {
                visited.insert((next_row, next_col));
                total_paths += self.count_paths((next_row, next_col), next_height, visited);
                visited.remove(&(next_row, next_col));
            }
        }

        total_paths
    }

    fn total_score(&self) -> i32 {
        i32::try_from(
            self.trailheads()
                .map(|start| self.count_reachable_nines(start))
                .sum::<usize>(),
        )
        .expect("score fits in i32")
    }

    fn total_rating(&self) -> i32 {
        let mut visited = HashSet::new();
        let mut total_rating = 0;
        for start in self.trailheads() {
            visited.clear();
            visited.insert(start);
            total_rating += self.count_paths(start, 0, &mut visited);
        }
        i32::try_from(total_rating).expect("value fits in i32")
    }
}

fn part1(input: &str) -> i32 {
    TopoMap::parse(input).total_score()
}

fn part2(input: &str) -> i32 {
    TopoMap::parse(input).total_rating()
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
        assert_eq!(part1(TEST_INPUT_1), 36);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 694);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 81);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 1497);
    }
}
