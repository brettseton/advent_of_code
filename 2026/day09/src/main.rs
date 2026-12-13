const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const COLUMN_WEIGHT: u64 = 1000;
const ALL_SIDES: u8 = 0b1111;

#[derive(Clone, Copy)]
enum Direction {
    Up,
    Right,
    Down,
    Left,
}

impl Direction {
    const ALL: [Self; 4] = [Self::Up, Self::Right, Self::Down, Self::Left];

    fn bit(self) -> u8 {
        1 << self as u8
    }

    fn opposite(self) -> Self {
        match self {
            Self::Up => Self::Down,
            Self::Right => Self::Left,
            Self::Down => Self::Up,
            Self::Left => Self::Right,
        }
    }
}

#[derive(Clone, Copy)]
enum Shape {
    Vertical,
    Horizontal,
    DownRight,
    DownLeft,
    UpRight,
    UpLeft,
}

impl Shape {
    const ALL: [Self; 6] = [
        Self::Vertical,
        Self::Horizontal,
        Self::DownRight,
        Self::DownLeft,
        Self::UpRight,
        Self::UpLeft,
    ];

    fn parse(symbol: u8) -> Option<Self> {
        match symbol {
            b'|' => Some(Self::Vertical),
            b'-' => Some(Self::Horizontal),
            b'F' => Some(Self::DownRight),
            b'7' => Some(Self::DownLeft),
            b'L' => Some(Self::UpRight),
            b'J' => Some(Self::UpLeft),
            _ => None,
        }
    }

    fn from_sides(sides: u8) -> Option<Self> {
        Self::ALL.into_iter().find(|shape| shape.sides() == sides)
    }

    fn sides(self) -> u8 {
        let [a, b] = match self {
            Self::Vertical => [Direction::Up, Direction::Down],
            Self::Horizontal => [Direction::Left, Direction::Right],
            Self::DownRight => [Direction::Down, Direction::Right],
            Self::DownLeft => [Direction::Down, Direction::Left],
            Self::UpRight => [Direction::Up, Direction::Right],
            Self::UpLeft => [Direction::Up, Direction::Left],
        };
        a.bit() | b.bit()
    }

    fn wire(self, direction: Direction) -> Wire {
        if self.sides() & direction.bit() != 0 {
            Wire::Connected
        } else {
            Wire::Cut
        }
    }

    fn print_time(self) -> u64 {
        match self {
            Self::Vertical => 2,
            Self::Horizontal => 3,
            Self::DownRight => 5,
            Self::DownLeft => 7,
            Self::UpRight => 11,
            Self::UpLeft => 13,
        }
    }
}

struct Board {
    stride: usize,
    traces: Vec<bool>,
    given: Vec<(usize, Shape)>,
}

impl Board {
    fn parse(input: &str) -> Self {
        let rows: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
        let width = rows.first().map_or(0, |row| row.len());
        let stride = width + 2;
        let mut traces = vec![false; stride * (rows.len() + 2)];
        let mut given = Vec::new();
        for (row, line) in rows.iter().enumerate() {
            assert_eq!(line.len(), width, "row {row} is ragged");
            for (col, &symbol) in line.iter().enumerate() {
                let cell = (row + 1) * stride + col + 1;
                traces[cell] = symbol != b'#';
                if symbol != b'#' && symbol != b'.' {
                    let shape = Shape::parse(symbol)
                        .unwrap_or_else(|| panic!("unknown tile {:?}", char::from(symbol)));
                    given.push((cell, shape));
                }
            }
        }
        Self {
            stride,
            traces,
            given,
        }
    }

    fn neighbour(&self, cell: usize, direction: Direction) -> usize {
        match direction {
            Direction::Up => cell - self.stride,
            Direction::Down => cell + self.stride,
            Direction::Left => cell - 1,
            Direction::Right => cell + 1,
        }
    }

    fn direction_between(&self, from: usize, to: usize) -> Option<Direction> {
        Direction::ALL
            .into_iter()
            .find(|&direction| self.neighbour(from, direction) == to)
    }

    fn deduce(&self, rule: Rule) -> Wiring<'_> {
        let mut wiring = Wiring::new(self, rule);
        for &(cell, shape) in &self.given {
            for direction in Direction::ALL {
                wiring.set(cell, direction, shape.wire(direction));
            }
        }
        wiring.settle();
        if let Some(paths) = &wiring.paths {
            assert_eq!(
                paths.links, paths.traces,
                "the loop cannot be finished without guessing"
            );
        }
        wiring
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Rule {
    Local,
    SingleLoop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Wire {
    Connected,
    Cut,
}

#[derive(Clone, Copy, Default)]
struct Sides {
    on: u8,
    off: u8,
}

impl Sides {
    fn wire(self, direction: Direction) -> Option<Wire> {
        if self.on & direction.bit() != 0 {
            Some(Wire::Connected)
        } else if self.off & direction.bit() != 0 {
            Some(Wire::Cut)
        } else {
            None
        }
    }

    fn mark(&mut self, direction: Direction, wire: Wire) {
        match wire {
            Wire::Connected => self.on |= direction.bit(),
            Wire::Cut => self.off |= direction.bit(),
        }
    }
}

struct Paths {
    other_end: Vec<usize>,
    links: usize,
    traces: usize,
}

impl Paths {
    fn link(&mut self, a: usize, b: usize) -> Option<(usize, usize)> {
        self.links += 1;
        let (end_a, end_b) = (self.other_end[a], self.other_end[b]);
        if end_a == b {
            assert_eq!(self.links, self.traces, "a loop closes without every trace");
            return None;
        }
        self.other_end[end_a] = end_b;
        self.other_end[end_b] = end_a;
        let single_link = (end_a, end_b) == (a, b);
        (!single_link && self.links + 1 < self.traces).then_some((end_a, end_b))
    }
}

struct Wiring<'a> {
    board: &'a Board,
    sides: Vec<Sides>,
    pending: Vec<usize>,
    paths: Option<Paths>,
}

impl<'a> Wiring<'a> {
    fn new(board: &'a Board, rule: Rule) -> Self {
        let mut sides = vec![
            Sides {
                on: 0,
                off: ALL_SIDES
            };
            board.traces.len()
        ];
        let mut pending = Vec::new();
        for (cell, _) in board.traces.iter().enumerate().filter(|&(_, &trace)| trace) {
            sides[cell].off = Direction::ALL
                .into_iter()
                .filter(|&direction| !board.traces[board.neighbour(cell, direction)])
                .fold(0, |off, direction| off | direction.bit());
            pending.push(cell);
        }
        let paths = (rule == Rule::SingleLoop).then(|| Paths {
            other_end: (0..board.traces.len()).collect(),
            links: 0,
            traces: pending.len(),
        });
        Self {
            board,
            sides,
            pending,
            paths,
        }
    }

    fn set(&mut self, cell: usize, direction: Direction, wire: Wire) {
        if let Some(known) = self.sides[cell].wire(direction) {
            assert_eq!(known, wire, "conflicting wiring at {cell}");
            return;
        }
        let next = self.board.neighbour(cell, direction);
        self.sides[cell].mark(direction, wire);
        self.sides[next].mark(direction.opposite(), wire);
        self.pending.extend([cell, next]);
        let ends = match (&mut self.paths, wire) {
            (Some(paths), Wire::Connected) => paths.link(cell, next),
            (Some(_), Wire::Cut) | (None, _) => None,
        };
        if let Some((a, b)) = ends
            && let Some(direction) = self.board.direction_between(a, b)
        {
            self.set(a, direction, Wire::Cut);
        }
    }

    fn settle(&mut self) {
        while let Some(cell) = self.pending.pop() {
            if !self.board.traces[cell] {
                continue;
            }
            let Sides { on, off } = self.sides[cell];
            let unknown = ALL_SIDES & !(on | off);
            assert!(
                on.count_ones() <= 2 && off.count_ones() <= 2,
                "no trace fits the tile at {cell}"
            );
            if unknown == 0 || (on.count_ones() < 2 && off.count_ones() < 2) {
                continue;
            }
            let wire = if off.count_ones() == 2 {
                Wire::Connected
            } else {
                Wire::Cut
            };
            for direction in Direction::ALL {
                if unknown & direction.bit() != 0 {
                    self.set(cell, direction, wire);
                }
            }
        }
    }

    fn print_time(&self) -> u64 {
        self.sides
            .iter()
            .enumerate()
            .filter_map(|(cell, sides)| {
                let shape = Shape::from_sides(sides.on)?;
                let (row, col) = (cell / self.board.stride - 1, cell % self.board.stride - 1);
                Some(shape.print_time() * (1 + row as u64 + COLUMN_WEIGHT * col as u64))
            })
            .sum()
    }
}

fn part1(input: &str) -> u64 {
    Board::parse(input).deduce(Rule::Local).print_time()
}

fn part2(input: &str) -> u64 {
    Board::parse(input).deduce(Rule::SingleLoop).print_time()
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
        assert_eq!(part1(TEST_INPUT_1), 290_521);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 7_937_823_281);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 662_985);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 8_778_441_737);
    }
}
