const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const MAX_SIDE: usize = 128;

#[derive(Clone, Copy, PartialEq, Eq)]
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

    fn is_horizontal(self) -> bool {
        matches!(self, Direction::East | Direction::West)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Cell {
    Wall,
    Empty,
    Slash,
    Backslash,
    Pipe,
    Dash,
}

impl Cell {
    fn from_byte(byte: u8) -> Cell {
        match byte {
            b'.' => Cell::Empty,
            b'/' => Cell::Slash,
            b'\\' => Cell::Backslash,
            b'|' => Cell::Pipe,
            b'-' => Cell::Dash,
            _ => panic!("unexpected character"),
        }
    }

    fn outputs(self, traveling: Direction) -> (Direction, Option<Direction>) {
        match (self, traveling) {
            (Cell::Slash, Direction::North) | (Cell::Backslash, Direction::South) => {
                (Direction::East, None)
            }
            (Cell::Slash, Direction::South) | (Cell::Backslash, Direction::North) => {
                (Direction::West, None)
            }
            (Cell::Slash, Direction::East) | (Cell::Backslash, Direction::West) => {
                (Direction::North, None)
            }
            (Cell::Slash, Direction::West) | (Cell::Backslash, Direction::East) => {
                (Direction::South, None)
            }
            (Cell::Pipe, Direction::East | Direction::West) => {
                (Direction::North, Some(Direction::South))
            }
            (Cell::Dash, Direction::North | Direction::South) => {
                (Direction::East, Some(Direction::West))
            }
            _ => (traveling, None),
        }
    }
}

#[derive(Clone, Copy)]
struct Segment {
    target: Option<usize>,
    slot: usize,
    empties: u128,
}

struct Contraption {
    transitions: Vec<[Option<Segment>; 2]>,
    width: usize,
    height: usize,
    stride: usize,
    padded: Vec<Cell>,
    node_ids: Vec<usize>,
    visited: Vec<u8>,
    lines: [u128; 2 * MAX_SIDE],
    pending: Vec<usize>,
}

impl Contraption {
    fn parse(input: &str) -> Self {
        let width = input.lines().next().expect("first line").len();
        let height = input.lines().count();
        assert!(
            width <= MAX_SIDE && height <= MAX_SIDE,
            "grid {width}x{height} exceeds {MAX_SIDE}x{MAX_SIDE}"
        );
        let stride = width + 2;
        let mut padded = vec![Cell::Wall; stride * (height + 2)];
        for (y, line) in input.lines().enumerate() {
            assert_eq!(
                line.len(),
                width,
                "row {y} has the same width as the first row"
            );
            for (x, byte) in line.bytes().enumerate() {
                padded[(y + 1) * stride + x + 1] = Cell::from_byte(byte);
            }
        }

        let mut node_ids = vec![usize::MAX; padded.len()];
        let mut nodes = Vec::new();
        for (index, &cell) in padded.iter().enumerate() {
            if cell != Cell::Wall && cell != Cell::Empty {
                node_ids[index] = nodes.len();
                nodes.push((index, cell));
            }
        }

        let mut contraption = Contraption {
            transitions: Vec::new(),
            width,
            height,
            stride,
            padded,
            node_ids,
            visited: vec![0; nodes.len()],
            lines: [0; 2 * MAX_SIDE],
            pending: Vec::new(),
        };
        contraption.transitions = nodes
            .iter()
            .flat_map(|&(index, cell)| {
                Direction::ALL.map(|arriving| {
                    let (first, second) = cell.outputs(arriving);
                    [Some(first), second].map(|exit| exit.map(|exit| contraption.ray(index, exit)))
                })
            })
            .collect();
        contraption
    }

    fn padded_index(&self, x: usize, y: usize) -> usize {
        (y + 1) * self.stride + x + 1
    }

    fn step(&self, index: usize, direction: Direction) -> usize {
        match direction {
            Direction::North => index - self.stride,
            Direction::East => index + 1,
            Direction::South => index + self.stride,
            Direction::West => index - 1,
        }
    }

    fn ray(&self, from: usize, direction: Direction) -> Segment {
        let (slot, mut position) = if direction.is_horizontal() {
            (from / self.stride - 1, from % self.stride)
        } else {
            (MAX_SIDE + from % self.stride - 1, from / self.stride)
        };
        let mut empties = 0u128;
        let mut index = from;
        loop {
            index = self.step(index, direction);
            position = match direction {
                Direction::North | Direction::West => position.wrapping_sub(1),
                Direction::East | Direction::South => position + 1,
            };
            match self.padded[index] {
                Cell::Wall => {
                    return Segment {
                        target: None,
                        slot,
                        empties,
                    };
                }
                Cell::Empty => empties |= 1 << (position - 1),
                Cell::Slash | Cell::Backslash | Cell::Pipe | Cell::Dash => {
                    return Segment {
                        target: Some(self.node_ids[index] * 4 + direction as usize),
                        slot,
                        empties,
                    };
                }
            }
        }
    }

    fn energized_from_west(&mut self) -> usize {
        let origin = self.padded_index(0, 0) - 1;
        self.get_num_energized(origin, Direction::East)
    }

    fn get_max_energized(&mut self) -> usize {
        let mut best = 0;
        for x in 0..self.width {
            let top = self.padded_index(x, 0) - self.stride;
            best = best.max(self.get_num_energized(top, Direction::South));
            let bottom = self.padded_index(x, self.height - 1) + self.stride;
            best = best.max(self.get_num_energized(bottom, Direction::North));
        }
        for y in 0..self.height {
            let left = self.padded_index(0, y) - 1;
            best = best.max(self.get_num_energized(left, Direction::East));
            let right = self.padded_index(self.width - 1, y) + 1;
            best = best.max(self.get_num_energized(right, Direction::West));
        }
        best
    }

    fn get_num_energized(&mut self, origin: usize, traveling: Direction) -> usize {
        self.visited.fill(0);
        self.lines = [0; 2 * MAX_SIDE];
        let mut node_count = 0;

        let first = self.ray(origin, traveling);
        self.lines[first.slot] |= first.empties;
        self.pending.clear();
        self.pending.extend(first.target);

        while let Some(state) = self.pending.pop() {
            let id = state / 4;
            let bit = 1 << (state % 4);
            if self.visited[id] & bit != 0 {
                continue;
            }
            if self.visited[id] == 0 {
                node_count += 1;
            }
            self.visited[id] |= bit;

            for segment in self.transitions[state].iter().flatten() {
                self.lines[segment.slot] |= segment.empties;
                self.pending.extend(segment.target);
            }
        }

        let (rows, cols) = self.lines.split_at_mut(MAX_SIDE);
        Self::transpose(cols.try_into().expect("column block"));
        let empties: usize = rows
            .iter()
            .zip(cols.iter())
            .map(|(row, col)| (row | col).count_ones() as usize)
            .sum();
        node_count + empties
    }

    fn transpose(matrix: &mut [u128; MAX_SIDE]) {
        let mut shift = MAX_SIDE / 2;
        let mut mask = u128::MAX >> shift;
        while shift != 0 {
            let mut k = 0;
            while k < MAX_SIDE {
                let t = ((matrix[k] >> shift) ^ matrix[k + shift]) & mask;
                matrix[k] ^= t << shift;
                matrix[k + shift] ^= t;
                k = (k + shift + 1) & !shift;
            }
            shift >>= 1;
            mask ^= mask << shift;
        }
    }
}

fn part1(input: &str) -> usize {
    Contraption::parse(input).energized_from_west()
}

fn part2(input: &str) -> usize {
    Contraption::parse(input).get_max_energized()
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
        assert_eq!(part1(TEST_INPUT_1), 46);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 8539);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 51);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 8674);
    }
}
