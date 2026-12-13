const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");
const TEST_INPUT_3: &str = include_str!("../input/test3.txt");

const TURN_COST: u32 = 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    const ALL: [Direction; 4] = [
        Direction::North,
        Direction::East,
        Direction::South,
        Direction::West,
    ];

    fn turn_left(self) -> Direction {
        Direction::ALL[(self as usize + 3) % 4]
    }

    fn turn_right(self) -> Direction {
        Direction::ALL[(self as usize + 1) % 4]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct State(usize);

impl State {
    fn new(cell: usize, direction: Direction) -> Self {
        State(cell * 4 + direction as usize)
    }

    fn cell(self) -> usize {
        self.0 / 4
    }

    fn direction(self) -> Direction {
        Direction::ALL[self.0 % 4]
    }

    fn turned(self, direction: Direction) -> Self {
        State::new(self.cell(), direction)
    }
}

#[derive(Debug)]
struct Maze {
    open: Vec<bool>,
    width: usize,
    start: usize,
    end: usize,
}

impl Maze {
    fn parse(input: &str) -> Self {
        let lines: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
        let width = lines[0].len();
        let height = lines.len();
        let mut open = vec![false; width * height];
        let mut start = None;
        let mut end = None;

        for (y, line) in lines.iter().enumerate() {
            assert_eq!(
                line.len(),
                width,
                "row {y} has the same width as the first row"
            );
            for (x, &byte) in line.iter().enumerate() {
                let index = y * width + x;
                open[index] = byte != b'#';
                match byte {
                    b'S' => start = Some(index),
                    b'E' => end = Some(index),
                    _ => {}
                }
            }
        }

        let maze = Self {
            open,
            width,
            start: start.expect("input has a start"),
            end: end.expect("input has an end"),
        };
        assert!(
            (0..width * height).all(|index| {
                let (x, y) = (index % width, index / width);
                let on_border = x == 0 || y == 0 || x == width - 1 || y == height - 1;
                !on_border || !maze.open[index]
            }),
            "border is walled"
        );
        maze
    }

    fn ahead(&self, cell: usize, direction: Direction) -> usize {
        match direction {
            Direction::North => cell - self.width,
            Direction::East => cell + 1,
            Direction::South => cell + self.width,
            Direction::West => cell - 1,
        }
    }

    fn behind(&self, cell: usize, direction: Direction) -> usize {
        self.ahead(cell, direction.turn_left().turn_left())
    }

    fn costs(&self) -> Vec<u32> {
        let mut costs = vec![u32::MAX; self.open.len() * 4];
        let mut buckets: Vec<Vec<usize>> = vec![vec![]; TURN_COST as usize + 1];
        let start = State::new(self.start, Direction::East);
        costs[start.0] = 0;
        buckets[0].push(start.0);
        let mut pending = 1usize;
        let mut cost = 0u32;

        while pending > 0 {
            let slot = cost as usize % buckets.len();
            while let Some(index) = buckets[slot].pop() {
                pending -= 1;
                if costs[index] != cost {
                    continue;
                }
                let state = State(index);
                if state.cell() == self.end {
                    continue;
                }
                let direction = state.direction();
                let ahead = self.ahead(state.cell(), direction);
                let mut relax = |next: State, next_cost: u32| {
                    if next_cost < costs[next.0] {
                        costs[next.0] = next_cost;
                        buckets[next_cost as usize % (TURN_COST as usize + 1)].push(next.0);
                        pending += 1;
                    }
                };
                if self.open[ahead] {
                    relax(State::new(ahead, direction), cost + 1);
                }
                relax(state.turned(direction.turn_left()), cost + TURN_COST);
                relax(state.turned(direction.turn_right()), cost + TURN_COST);
            }
            cost += 1;
        }

        costs
    }

    fn cheapest_end(&self, costs: &[u32]) -> u32 {
        Direction::ALL
            .iter()
            .map(|&direction| costs[State::new(self.end, direction).0])
            .min()
            .expect("four directions")
    }

    fn best_cost(&self) -> u32 {
        self.cheapest_end(&self.costs())
    }

    fn optimal_tile_count(&self) -> usize {
        let costs = self.costs();
        let costs = costs.as_slice();
        let best = self.cheapest_end(costs);
        let mut on_path = vec![false; costs.len()];
        let mut stack = vec![];
        for direction in Direction::ALL {
            let state = State::new(self.end, direction);
            if costs[state.0] == best {
                on_path[state.0] = true;
                stack.push(state);
            }
        }

        while let Some(state) = stack.pop() {
            let cost = costs[state.0];
            let direction = state.direction();
            let behind = self.behind(state.cell(), direction);
            let predecessors = [
                (self.open[behind].then(|| State::new(behind, direction)), 1),
                (Some(state.turned(direction.turn_left())), TURN_COST),
                (Some(state.turned(direction.turn_right())), TURN_COST),
            ];
            for (predecessor, step_cost) in predecessors {
                let Some(predecessor) = predecessor else {
                    continue;
                };
                let reaches = costs[predecessor.0]
                    .checked_add(step_cost)
                    .is_some_and(|total| total == cost);
                if reaches && predecessor.cell() != self.end && !on_path[predecessor.0] {
                    on_path[predecessor.0] = true;
                    stack.push(predecessor);
                }
            }
        }

        let mut tiles = vec![false; self.open.len()];
        for (index, _) in on_path.iter().enumerate().filter(|&(_, &marked)| marked) {
            tiles[index / 4] = true;
        }
        tiles.iter().filter(|&&tile| tile).count()
    }
}

fn part1(input: &str) -> i32 {
    Maze::parse(input).best_cost().cast_signed()
}

fn part2(input: &str) -> i32 {
    i32::try_from(Maze::parse(input).optimal_tile_count()).expect("tile count fits in i32")
}

fn main() {
    println!("Part 1 test 1: {}", part1(TEST_INPUT_1));
    println!("Part 1 test 2: {}", part1(TEST_INPUT_2));
    println!("Part 1 test 3: {}", part1(TEST_INPUT_3));

    println!("Part 2 test 1: {}", part2(TEST_INPUT_1));
    println!("Part 2 test 2: {}", part2(TEST_INPUT_2));
    println!("Part 2 test 3: {}", part2(TEST_INPUT_3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1_part1() {
        assert_eq!(part1(TEST_INPUT_1), 7036);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 11048);
    }

    #[test]
    fn test3_part1() {
        assert_eq!(part1(TEST_INPUT_3), 143_580);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 45);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 64);
    }

    #[test]
    fn test3_part2() {
        assert_eq!(part2(TEST_INPUT_3), 645);
    }
}
