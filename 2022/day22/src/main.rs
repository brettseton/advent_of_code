const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Facing {
    Right = 0,
    Down = 1,
    Left = 2,
    Up = 3,
}

impl Facing {
    fn turn_left(self) -> Self {
        match self {
            Facing::Right => Facing::Up,
            Facing::Down => Facing::Right,
            Facing::Left => Facing::Down,
            Facing::Up => Facing::Left,
        }
    }
    fn turn_right(self) -> Self {
        match self {
            Facing::Right => Facing::Down,
            Facing::Down => Facing::Left,
            Facing::Left => Facing::Up,
            Facing::Up => Facing::Right,
        }
    }
    fn delta(self) -> (isize, isize) {
        match self {
            Facing::Right => (0, 1),
            Facing::Down => (1, 0),
            Facing::Left => (0, -1),
            Facing::Up => (-1, 0),
        }
    }
}

enum Instruction {
    Move(i32),
    Left,
    Right,
}

impl Instruction {
    fn parse_all(input: &str) -> Vec<Self> {
        let mut result = Vec::new();
        let mut num = 0;
        for c in input.chars() {
            if let Some(digit) = c.to_digit(10) {
                num = num * 10 + i32::try_from(digit).expect("a decimal digit fits in i32");
            } else {
                if num > 0 {
                    result.push(Instruction::Move(num));
                    num = 0;
                }
                match c {
                    'L' => result.push(Instruction::Left),
                    'R' => result.push(Instruction::Right),
                    _ => {}
                }
            }
        }
        if num > 0 {
            result.push(Instruction::Move(num));
        }
        result
    }
}

struct Board {
    grid: Vec<Vec<char>>,
    height: usize,
}

impl Board {
    fn parse(input: &str) -> Self {
        let grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
        let height = grid.len();
        Board { grid, height }
    }

    fn get(&self, r: usize, c: usize) -> char {
        self.grid
            .get(r)
            .and_then(|row| row.get(c))
            .copied()
            .unwrap_or(' ')
    }

    fn neighbor(&self, r: usize, c: usize, (dr, dc): (isize, isize)) -> Option<(usize, usize)> {
        let nr = r.checked_add_signed(dr)?;
        let nc = c.checked_add_signed(dc)?;
        (self.get(nr, nc) != ' ').then_some((nr, nc))
    }
}

trait WrappingStrategy {
    fn next_pos(&self, board: &Board, r: usize, c: usize, f: Facing) -> (usize, usize, Facing);
}

trait FromBoard: WrappingStrategy {
    fn from_board(board: &Board) -> Self;
}

struct FlatWrapping;
impl WrappingStrategy for FlatWrapping {
    fn next_pos(&self, board: &Board, r: usize, c: usize, f: Facing) -> (usize, usize, Facing) {
        if let Some((nr, nc)) = board.neighbor(r, c, f.delta()) {
            return (nr, nc, f);
        }

        match f {
            Facing::Right => {
                let nc = board.grid[r]
                    .iter()
                    .position(|&ch| ch != ' ')
                    .expect("every row has a non-blank tile");
                (r, nc, f)
            }
            Facing::Left => {
                let nc = board.grid[r]
                    .iter()
                    .rposition(|&ch| ch != ' ')
                    .expect("every row has a non-blank tile");
                (r, nc, f)
            }
            Facing::Down => {
                let nr = (0..board.height)
                    .find(|&row_idx| board.get(row_idx, c) != ' ')
                    .expect("every column has a non-blank tile");
                (nr, c, f)
            }
            Facing::Up => {
                let nr = (0..board.height)
                    .rev()
                    .find(|&row_idx| board.get(row_idx, c) != ' ')
                    .expect("every column has a non-blank tile");
                (nr, c, f)
            }
        }
    }
}

impl FromBoard for FlatWrapping {
    fn from_board(_: &Board) -> Self {
        FlatWrapping
    }
}

struct CubeWrapping {
    face_size: usize,
}

impl FromBoard for CubeWrapping {
    fn from_board(board: &Board) -> Self {
        let total_tiles: usize = board
            .grid
            .iter()
            .map(|row| row.iter().filter(|&&ch| ch == '.' || ch == '#').count())
            .sum();
        let face_size = (total_tiles / 6).isqrt();
        CubeWrapping { face_size }
    }
}

impl CubeWrapping {
    fn wrap_example(
        &self,
        _board: &Board,
        r: usize,
        c: usize,
        f: Facing,
    ) -> (usize, usize, Facing) {
        let size = self.face_size;
        let face_r = r / size;
        let face_c = c / size;
        let off_r = r % size;
        let off_c = c % size;

        let (nr, nc, nf) = match (face_r, face_c, f) {
            (0, 2, Facing::Up) => (size, size - 1 - off_c, Facing::Down),
            (0, 2, Facing::Left) => (size, size + off_r, Facing::Down),
            (0, 2, Facing::Right) => (3 * size - 1 - off_r, 4 * size - 1, Facing::Left),
            (1, 0, Facing::Up) => (0, 3 * size - 1 - off_c, Facing::Down),
            (1, 0, Facing::Down) => (3 * size - 1, 3 * size - 1 - off_c, Facing::Up),
            (1, 0, Facing::Left) => (3 * size - 1, 4 * size - 1 - off_r, Facing::Up),
            (1, 1, Facing::Up) => (off_c, 2 * size, Facing::Right),
            (1, 1, Facing::Down) => (3 * size - 1 - off_c, 2 * size, Facing::Right),
            (1, 2, Facing::Right) => (2 * size, 4 * size - 1 - off_r, Facing::Down),
            (2, 2, Facing::Down) => (2 * size - 1, size - 1 - off_c, Facing::Up),
            (2, 2, Facing::Left) => (2 * size - 1, 2 * size - 1 - off_r, Facing::Up),
            (2, 3, Facing::Up) => (2 * size - 1 - off_c, 3 * size - 1, Facing::Left),
            (2, 3, Facing::Down) => (2 * size - 1 - off_c, 0, Facing::Right),
            (2, 3, Facing::Right) => (size - 1 - off_r, 3 * size - 1, Facing::Left),
            _ => unreachable!("Invalid wrap for example: ({}, {}, {:?})", r, c, f),
        };
        (nr, nc, nf)
    }

    fn wrap_input(&self, _board: &Board, r: usize, c: usize, f: Facing) -> (usize, usize, Facing) {
        let size = self.face_size;
        let face_r = r / size;
        let face_c = c / size;
        let off_r = r % size;
        let off_c = c % size;

        let (nr, nc, nf) = match (face_r, face_c, f) {
            (0, 1, Facing::Up) => (3 * size + off_c, 0, Facing::Right),
            (0, 1, Facing::Left) => (3 * size - 1 - off_r, 0, Facing::Right),
            (0, 2, Facing::Up) => (4 * size - 1, off_c, Facing::Up),
            (0, 2, Facing::Down) => (size + off_c, 2 * size - 1, Facing::Left),
            (0, 2, Facing::Right) => (3 * size - 1 - off_r, 2 * size - 1, Facing::Left),
            (1, 1, Facing::Left) => (2 * size, off_r, Facing::Down),
            (1, 1, Facing::Right) => (size - 1, 2 * size + off_r, Facing::Up),
            (2, 1, Facing::Down) => (3 * size + off_c, size - 1, Facing::Left),
            (2, 1, Facing::Right) => (size - 1 - off_r, 3 * size - 1, Facing::Left),
            (2, 0, Facing::Up) => (size + off_c, size, Facing::Right),
            (2, 0, Facing::Left) => (size - 1 - off_r, size, Facing::Right),
            (3, 0, Facing::Down) => (0, 2 * size + off_c, Facing::Down),
            (3, 0, Facing::Left) => (0, size + off_r, Facing::Down),
            (3, 0, Facing::Right) => (3 * size - 1, size + off_r, Facing::Up),
            _ => unreachable!("Invalid wrap for input: ({}, {}, {:?})", r, c, f),
        };
        (nr, nc, nf)
    }
}

impl WrappingStrategy for CubeWrapping {
    fn next_pos(&self, board: &Board, r: usize, c: usize, f: Facing) -> (usize, usize, Facing) {
        if let Some((nr, nc)) = board.neighbor(r, c, f.delta()) {
            return (nr, nc, f);
        }

        if self.face_size == 4 {
            self.wrap_example(board, r, c, f)
        } else {
            self.wrap_input(board, r, c, f)
        }
    }
}

struct Puzzle {
    board: Board,
    instructions: Vec<Instruction>,
}

impl Puzzle {
    fn parse(input: &str) -> Self {
        let (map_part, path_part) = input
            .split_once("\n\n")
            .expect("a blank line separates the map from the path");
        Self {
            board: Board::parse(map_part),
            instructions: Instruction::parse_all(path_part),
        }
    }

    fn password<S: FromBoard>(&self) -> usize {
        let strategy = S::from_board(&self.board);
        let mut navigator = Navigator::new(&self.board);
        navigator.follow_instructions(&self.board, &self.instructions, &strategy);
        navigator.password()
    }
}

struct Navigator {
    r: usize,
    c: usize,
    f: Facing,
}

impl Navigator {
    fn new(board: &Board) -> Self {
        let r = 0;
        let c = board.grid[0]
            .iter()
            .position(|&ch| ch == '.')
            .expect("the top row has an open tile");
        let f = Facing::Right;
        Navigator { r, c, f }
    }

    fn follow_instructions(
        &mut self,
        board: &Board,
        instructions: &[Instruction],
        strategy: &impl WrappingStrategy,
    ) {
        for inst in instructions {
            match inst {
                Instruction::Left => self.f = self.f.turn_left(),
                Instruction::Right => self.f = self.f.turn_right(),
                Instruction::Move(steps) => {
                    for _ in 0..*steps {
                        let (nr, nc, nf) = strategy.next_pos(board, self.r, self.c, self.f);
                        if board.grid[nr][nc] == '#' {
                            break;
                        }
                        self.r = nr;
                        self.c = nc;
                        self.f = nf;
                    }
                }
            }
        }
    }

    fn password(&self) -> usize {
        1000 * (self.r + 1) + 4 * (self.c + 1) + self.f as usize
    }
}

fn part1(input: &str) -> usize {
    Puzzle::parse(input).password::<FlatWrapping>()
}

fn part2(input: &str) -> usize {
    Puzzle::parse(input).password::<CubeWrapping>()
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
        assert_eq!(part1(TEST_INPUT_1), 6032);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 191_010);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 5031);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 55364);
    }
}
