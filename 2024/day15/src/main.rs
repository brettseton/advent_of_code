const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");
const TEST_INPUT_3: &str = include_str!("../input/test3.txt");

#[derive(Debug, Clone, Copy, PartialEq)]
enum Cell {
    Empty,
    Wall,
    Box,
    BoxLeft,
    BoxRight,
    Robot,
}

struct Warehouse {
    grid: Vec<Vec<Cell>>,
    robot_pos: Position,
}

struct Position {
    x: usize,
    y: usize,
}

impl Warehouse {
    fn from_map(input: &str, wide_boxes: bool) -> Self {
        let mut grid = Vec::new();
        let mut robot_pos = Position { x: 0, y: 0 };

        for (row, line) in input.lines().enumerate() {
            let mut grid_row = Vec::new();
            let chars: Vec<char> = line.chars().collect();
            let mut col = 0;
            for c in chars {
                if wide_boxes {
                    match c {
                        '#' => {
                            grid_row.push(Cell::Wall);
                            grid_row.push(Cell::Wall);
                            col += 1;
                        }
                        'O' => {
                            grid_row.push(Cell::BoxLeft);
                            grid_row.push(Cell::BoxRight);
                            col += 1;
                        }
                        '@' => {
                            robot_pos = Position { x: col, y: row };
                            grid_row.push(Cell::Robot);
                            grid_row.push(Cell::Empty);
                            col += 1;
                        }
                        '.' => {
                            grid_row.push(Cell::Empty);
                            grid_row.push(Cell::Empty);
                            col += 1;
                        }
                        _ => col += 1,
                    }
                } else {
                    let cell = match c {
                        '#' => Cell::Wall,
                        'O' => Cell::Box,
                        '@' => {
                            robot_pos = Position { x: col, y: row };
                            Cell::Robot
                        }
                        _ => Cell::Empty,
                    };
                    grid_row.push(cell);
                }
                col += 1;
            }
            if !grid_row.is_empty() {
                grid.push(grid_row);
            }
        }

        Self { grid, robot_pos }
    }

    fn try_move(&mut self, direction: char) {
        let (dx, dy) = match direction {
            '^' => (0, -1),
            'v' => (0, 1),
            '<' => (-1, 0),
            '>' => (1, 0),
            _ => return,
        };

        let new_col =
            usize::try_from(i32::try_from(self.robot_pos.x).expect("value fits in i32") + dx)
                .expect("value fits in usize");
        let new_row =
            usize::try_from(i32::try_from(self.robot_pos.y).expect("value fits in i32") + dy)
                .expect("value fits in usize");

        if new_row >= self.grid.len() || new_col >= self.grid[0].len() {
            return;
        }

        match self.grid[new_row][new_col] {
            Cell::Empty => {
                self.grid[self.robot_pos.y][self.robot_pos.x] = Cell::Empty;
                self.grid[new_row][new_col] = Cell::Robot;
                self.robot_pos = Position {
                    x: new_col,
                    y: new_row,
                };
            }
            Cell::Box => {
                match self.can_push_box(new_row, new_col, dx, dy) {
                    Some(pos) => {
                        self.grid[pos.y][pos.x] = Cell::Box;
                    }
                    None => return,
                }

                self.grid[self.robot_pos.y][self.robot_pos.x] = Cell::Empty;
                self.grid[new_row][new_col] = Cell::Robot;
                self.robot_pos = Position {
                    x: new_col,
                    y: new_row,
                };
            }
            Cell::BoxLeft | Cell::BoxRight => {
                if !self.can_push_wide_box(new_row, new_col, dx, dy) {
                    return;
                }

                self.push_wide_box(new_row, new_col, dx, dy);

                self.grid[self.robot_pos.y][self.robot_pos.x] = Cell::Empty;
                self.grid[new_row][new_col] = Cell::Robot;
                self.robot_pos = Position {
                    x: new_col,
                    y: new_row,
                };
            }
            Cell::Wall | Cell::Robot => {}
        }
    }

    fn can_push_box(&self, row: usize, col: usize, dx: i32, dy: i32) -> Option<Position> {
        let mut curr_row = row;
        let mut curr_col = col;

        while curr_row < self.grid.len() && curr_col < self.grid[0].len() {
            match self.grid[curr_row][curr_col] {
                Cell::Wall => return None,
                Cell::Empty => {
                    return Some(Position {
                        x: curr_col,
                        y: curr_row,
                    });
                }
                Cell::Box | Cell::BoxLeft | Cell::BoxRight | Cell::Robot => {}
            }
            curr_col = usize::try_from(i32::try_from(curr_col).expect("value fits in i32") + dx)
                .expect("value fits in usize");
            curr_row = usize::try_from(i32::try_from(curr_row).expect("value fits in i32") + dy)
                .expect("value fits in usize");
        }
        None
    }

    fn can_push_wide_box(&self, row: usize, col: usize, dx: i32, dy: i32) -> bool {
        let curr_cell = self.grid[row][col];
        if curr_cell == Cell::Empty {
            return true;
        }
        if curr_cell == Cell::Wall {
            return false;
        }

        if dx != 0 {
            let next_col = usize::try_from(i32::try_from(col).expect("value fits in i32") + dx * 2)
                .expect("value fits in usize");
            self.can_push_wide_box(row, next_col, dx, dy)
        } else {
            let partner_col = if curr_cell == Cell::BoxLeft {
                col + 1
            } else {
                col - 1
            };

            let next_row = usize::try_from(i32::try_from(row).expect("value fits in i32") + dy)
                .expect("value fits in usize");
            self.can_push_wide_box(next_row, partner_col, dx, dy)
                && self.can_push_wide_box(next_row, col, dx, dy)
        }
    }

    fn push_wide_box(&mut self, row: usize, col: usize, dx: i32, dy: i32) {
        let curr_cell = self.grid[row][col];

        if curr_cell == Cell::Empty {
            return;
        }

        if dx != 0 {
            let next_col = usize::try_from(i32::try_from(col).expect("value fits in i32") + dx)
                .expect("value fits in usize");
            self.push_wide_box(row, next_col, dx, dy);
            self.grid[row][next_col] = curr_cell;
        } else {
            let partner_col = if curr_cell == Cell::BoxLeft {
                col + 1
            } else {
                col - 1
            };

            let next_row = usize::try_from(i32::try_from(row).expect("value fits in i32") + dy)
                .expect("value fits in usize");

            self.push_wide_box(next_row, col, dx, dy);
            self.push_wide_box(next_row, partner_col, dx, dy);

            self.grid[next_row][col] = curr_cell;
            self.grid[next_row][partner_col] = self.grid[row][partner_col];

            self.grid[row][col] = Cell::Empty;
            self.grid[row][partner_col] = Cell::Empty;
        }
    }

    fn calculate_gps_sum(&self) -> i32 {
        let mut sum = 0;
        for (row, grid_row) in self.grid.iter().enumerate() {
            for (col, cell) in grid_row.iter().enumerate() {
                match cell {
                    Cell::Box | Cell::BoxLeft => {
                        sum += i32::try_from(100 * row + col).expect("value fits in i32");
                    }
                    Cell::Empty | Cell::Wall | Cell::BoxRight | Cell::Robot => {}
                }
            }
        }
        sum
    }
}

struct Puzzle {
    warehouse: Warehouse,
    moves: String,
}

impl Puzzle {
    fn parse(input: &str, wide_boxes: bool) -> Self {
        let mut parts = input.split("\n\n");
        let warehouse = Warehouse::from_map(
            parts.next().expect("input starts with the warehouse map"),
            wide_boxes,
        );
        let moves = parts
            .next()
            .expect("the moves follow the warehouse map")
            .chars()
            .filter(|c| "^v<>".contains(*c))
            .collect();
        Self { warehouse, moves }
    }

    fn gps_sum_after_moves(mut self) -> i32 {
        for movement in self.moves.chars() {
            self.warehouse.try_move(movement);
        }
        self.warehouse.calculate_gps_sum()
    }
}

fn part1(input: &str) -> i32 {
    Puzzle::parse(input, false).gps_sum_after_moves()
}

fn part2(input: &str) -> i32 {
    Puzzle::parse(input, true).gps_sum_after_moves()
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
        assert_eq!(part1(TEST_INPUT_1), 10092);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 2028);
    }

    #[test]
    fn test3_part1() {
        assert_eq!(part1(TEST_INPUT_3), 1_429_911);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 9021);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 1751);
    }

    #[test]
    fn test3_part2() {
        assert_eq!(part2(TEST_INPUT_3), 1_453_087);
    }
}
