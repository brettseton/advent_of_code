use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashSet};

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
struct Position {
    x: usize,
    y: usize,
}

#[derive(Copy, Clone, Eq, PartialEq)]
struct State {
    cost: i32,
    position: Position,
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        other.cost.cmp(&self.cost)
    }
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

struct FallingBytes(Vec<(usize, usize)>);

impl FallingBytes {
    fn parse(input: &str) -> Self {
        Self(
            input
                .lines()
                .map(|line| {
                    let coords: Vec<usize> = line
                        .split(',')
                        .map(|s| s.trim().parse().expect("coordinates are integers"))
                        .collect();
                    (coords[0], coords[1])
                })
                .collect(),
        )
    }

    fn shortest_path_after(&self, size: usize, take: usize) -> i32 {
        let mut grid = vec![vec!['.'; size]; size];

        for (x, y) in self.0.iter().take(take) {
            grid[*y][*x] = '#';
        }

        Self::find_shortest_path(
            &grid,
            Position { x: 0, y: 0 },
            Position {
                x: size - 1,
                y: size - 1,
            },
        )
    }

    fn first_blocking_byte(&self, size: usize) -> String {
        let mut step_size = self.0.len() / 2;
        let mut take = step_size;
        while step_size > 0 {
            let result = self.shortest_path_after(size, take);

            step_size /= 2;

            if result == -1 {
                take -= step_size;
            } else {
                take += step_size;
            }
        }

        format!("{},{}", self.0[take].0, self.0[take].1)
    }

    fn find_shortest_path(grid: &[Vec<char>], start: Position, goal: Position) -> i32 {
        let directions = vec![(1, 0), (0, 1), (-1, 0), (0, -1)];
        let mut heap = BinaryHeap::new();
        let mut visited = HashSet::new();

        heap.push(State {
            cost: 0,
            position: start,
        });

        while let Some(State { cost, position }) = heap.pop() {
            if position == goal {
                return cost;
            }

            if !visited.insert(position) {
                continue;
            }

            for &(dx, dy) in &directions {
                let new_x = isize::try_from(position.x).expect("value fits in isize") + dx;
                let new_y = isize::try_from(position.y).expect("value fits in isize") + dy;

                if new_x >= 0
                    && new_x < isize::try_from(grid.len()).expect("value fits in isize")
                    && new_y >= 0
                    && new_y < isize::try_from(grid[0].len()).expect("value fits in isize")
                {
                    let new_position = Position {
                        x: usize::try_from(new_x).expect("value fits in usize"),
                        y: usize::try_from(new_y).expect("value fits in usize"),
                    };
                    if grid[new_position.y][new_position.x] == '#' {
                        continue;
                    }
                    heap.push(State {
                        cost: cost + 1,
                        position: new_position,
                    });
                }
            }
        }

        -1
    }
}

fn part1(input: &str, size: usize, take: usize) -> i32 {
    FallingBytes::parse(input).shortest_path_after(size, take)
}

fn part2(input: &str, size: usize) -> String {
    FallingBytes::parse(input).first_blocking_byte(size)
}

fn main() {
    println!("Part 1 test 1: {}", part1(TEST_INPUT_1, 7, 12));
    println!("Part 1 test 2: {}", part1(TEST_INPUT_2, 71, 1024));

    println!("Part 2 test 1: {}", part2(TEST_INPUT_1, 7));
    println!("Part 2 test 2: {}", part2(TEST_INPUT_2, 71));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1_part1() {
        assert_eq!(part1(TEST_INPUT_1, 7, 12), 22);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2, 71, 1024), 348);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1, 7), "6,1");
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2, 71), "54,44");
    }
}
