const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Up,
    Right,
    Down,
    Left,
}

impl Direction {
    const ALL: [Direction; 4] = [
        Direction::Up,
        Direction::Right,
        Direction::Down,
        Direction::Left,
    ];

    fn turn_right(self) -> Direction {
        match self {
            Direction::Up => Direction::Right,
            Direction::Right => Direction::Down,
            Direction::Down => Direction::Left,
            Direction::Left => Direction::Up,
        }
    }

    fn index(self) -> usize {
        self as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Open,
    Wall,
    Border,
}

#[derive(Debug)]
struct Grid {
    cells: Vec<Cell>,
    width: usize,
    start: usize,
    next_wall: [Vec<u32>; 4],
}

impl Grid {
    fn parse(input: &str) -> Self {
        let lines: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
        let width = lines[0].len() + 2;
        let height = lines.len() + 2;
        let mut cells = vec![Cell::Border; width * height];
        let mut start = None;

        for (y, line) in lines.iter().enumerate() {
            for (x, &byte) in line.iter().enumerate() {
                let index = (y + 1) * width + x + 1;
                cells[index] = if byte == b'#' { Cell::Wall } else { Cell::Open };
                if byte == b'^' {
                    start = Some(index);
                }
            }
        }

        let mut grid = Grid {
            cells,
            width,
            start: start.expect("input has a start"),
            next_wall: [vec![], vec![], vec![], vec![]],
        };
        for direction in Direction::ALL {
            grid.next_wall[direction.index()] = grid.build_next_wall(direction);
        }
        grid
    }

    fn step(&self, index: usize, direction: Direction) -> usize {
        match direction {
            Direction::Up => index - self.width,
            Direction::Right => index + 1,
            Direction::Down => index + self.width,
            Direction::Left => index - 1,
        }
    }

    fn build_next_wall(&self, direction: Direction) -> Vec<u32> {
        let mut table = vec![0u32; self.cells.len()];
        let height = self.cells.len() / self.width;
        let mut visit = |index: usize, ahead: usize| {
            table[index] = if self.cells[ahead] == Cell::Open {
                table[ahead]
            } else {
                u32::try_from(ahead).expect("cell index fits in u32")
            };
        };
        match direction {
            Direction::Up => {
                for y in 1..height - 1 {
                    for x in 1..self.width - 1 {
                        let index = y * self.width + x;
                        visit(index, index - self.width);
                    }
                }
            }
            Direction::Down => {
                for y in (1..height - 1).rev() {
                    for x in 1..self.width - 1 {
                        let index = y * self.width + x;
                        visit(index, index + self.width);
                    }
                }
            }
            Direction::Left => {
                for y in 1..height - 1 {
                    for x in 1..self.width - 1 {
                        let index = y * self.width + x;
                        visit(index, index - 1);
                    }
                }
            }
            Direction::Right => {
                for y in 1..height - 1 {
                    for x in (1..self.width - 1).rev() {
                        let index = y * self.width + x;
                        visit(index, index + 1);
                    }
                }
            }
        }
        table
    }

    fn first_blocker(&self, from: usize, direction: Direction, extra_wall: Option<usize>) -> usize {
        let wall = self.next_wall[direction.index()][from] as usize;
        let Some(extra) = extra_wall else {
            return wall;
        };
        let (from_x, from_y) = (from % self.width, from / self.width);
        let (extra_x, extra_y) = (extra % self.width, extra / self.width);
        let (wall_x, wall_y) = (wall % self.width, wall / self.width);
        let blocks = match direction {
            Direction::Up => extra_x == from_x && extra_y < from_y && extra_y > wall_y,
            Direction::Down => extra_x == from_x && extra_y > from_y && extra_y < wall_y,
            Direction::Left => extra_y == from_y && extra_x < from_x && extra_x > wall_x,
            Direction::Right => extra_y == from_y && extra_x > from_x && extra_x < wall_x,
        };
        if blocks { extra } else { wall }
    }

    fn walk_path(&self) -> Vec<(usize, Direction)> {
        let mut path = vec![];
        let mut position = self.start;
        let mut direction = Direction::Up;
        loop {
            let ahead = self.step(position, direction);
            match self.cells[ahead] {
                Cell::Border => return path,
                Cell::Wall => direction = direction.turn_right(),
                Cell::Open => {
                    path.push((position, direction));
                    position = ahead;
                }
            }
        }
    }

    fn loops_with_wall(
        &self,
        position: usize,
        direction: Direction,
        wall: usize,
        seen: &mut [u32],
        stamp: u32,
    ) -> bool {
        let mut position = position;
        let mut direction = direction;
        loop {
            let blocker = self.first_blocker(position, direction, Some(wall));
            if self.cells[blocker] == Cell::Border {
                return false;
            }
            position = self.step_back(blocker, direction);
            direction = direction.turn_right();
            let slot = position * 4 + direction.index();
            if seen[slot] == stamp {
                return true;
            }
            seen[slot] = stamp;
        }
    }

    fn step_back(&self, index: usize, direction: Direction) -> usize {
        self.step(index, direction.turn_right().turn_right())
    }

    fn count_visited(&self) -> i32 {
        let mut visited = vec![false; self.cells.len()];
        visited[self.start] = true;
        let mut count = 1;
        for (position, direction) in self.walk_path() {
            let ahead = self.step(position, direction);
            if !visited[ahead] {
                visited[ahead] = true;
                count += 1;
            }
        }
        count
    }

    fn count_loop_positions(&self) -> i32 {
        let mut tried = vec![false; self.cells.len()];
        tried[self.start] = true;
        let mut seen = vec![0u32; self.cells.len() * 4];
        let mut stamp = 0;
        let mut loop_positions = 0;

        for (position, direction) in self.walk_path() {
            let wall = self.step(position, direction);
            if tried[wall] {
                continue;
            }
            tried[wall] = true;
            stamp += 1;
            if self.loops_with_wall(position, direction.turn_right(), wall, &mut seen, stamp) {
                loop_positions += 1;
            }
        }

        loop_positions
    }
}

fn part1(input: &str) -> i32 {
    Grid::parse(input).count_visited()
}

fn part2(input: &str) -> i32 {
    Grid::parse(input).count_loop_positions()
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
        assert_eq!(part1(TEST_INPUT_1), 41);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 5131);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 6);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 1784);
    }
}
