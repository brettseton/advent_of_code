const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

type Row = u128;

struct BlizzardBasin {
    width: usize,
    height: usize,
    column_mask: Row,
    right: Vec<Row>,
    left: Vec<Row>,
    down: Vec<Row>,
    up: Vec<Row>,
}

#[derive(Clone, Copy)]
enum Trip {
    Forward,
    Back,
}

impl BlizzardBasin {
    fn parse(input: &str) -> Self {
        let lines: Vec<&str> = input.trim().lines().collect();
        let height = lines.len() - 2;
        let width = lines[0].len() - 2;
        assert!(
            width < Row::BITS as usize,
            "valley width {width} must fit in a {}-bit row",
            Row::BITS
        );

        let mut right = vec![0; height];
        let mut left = vec![0; height];
        let mut down = vec![0; height];
        let mut up = vec![0; height];
        for (r, line) in lines[1..=height].iter().enumerate() {
            for (c, byte) in line.bytes().skip(1).take(width).enumerate() {
                let bit: Row = 1 << c;
                match byte {
                    b'>' => right[r] |= bit,
                    b'<' => left[r] |= bit,
                    b'v' => down[r] |= bit,
                    b'^' => up[r] |= bit,
                    _ => {}
                }
            }
        }

        Self {
            width,
            height,
            column_mask: (1 << width) - 1,
            right,
            left,
            down,
            up,
        }
    }

    fn crossing_time(&self) -> usize {
        self.shortest_path(Trip::Forward, 0)
    }

    fn round_trip_time(&self) -> usize {
        let t1 = self.crossing_time();
        let t2 = self.shortest_path(Trip::Back, t1);
        self.shortest_path(Trip::Forward, t2)
    }

    fn rotate_left(&self, row: Row, by: usize) -> Row {
        if by == 0 {
            row
        } else {
            ((row << by) | (row >> (self.width - by))) & self.column_mask
        }
    }

    fn blizzards_at(&self, t: usize, out: &mut [Row]) {
        let (tw, th) = (t % self.width, t % self.height);
        for r in 0..self.height {
            out[r + 1] = self.rotate_left(self.right[r], tw)
                | self.rotate_left(self.left[r], (self.width - tw) % self.width)
                | self.down[(r + self.height - th) % self.height]
                | self.up[(r + th) % self.height];
        }
    }

    fn shortest_path(&self, trip: Trip, start_time: usize) -> usize {
        let rows = self.height + 2;
        let (start_row, start_col, end_row, end_col) = match trip {
            Trip::Forward => (0, 0, rows - 1, self.width - 1),
            Trip::Back => (rows - 1, self.width - 1, 0, 0),
        };
        let mut open: Vec<Row> = vec![self.column_mask; rows];
        open[0] = 1;
        open[rows - 1] = 1 << (self.width - 1);

        let mut frontier = vec![0; rows];
        frontier[start_row] = 1 << start_col;
        let mut blizzards = vec![0; rows];
        let mut next = vec![0; rows];

        for t in start_time.. {
            self.blizzards_at(t + 1, &mut blizzards);
            for r in 0..rows {
                let above = if r > 0 { frontier[r - 1] } else { 0 };
                let below = if r + 1 < rows { frontier[r + 1] } else { 0 };
                let f = frontier[r];
                next[r] = (f | (f << 1) | (f >> 1) | above | below) & open[r] & !blizzards[r];
            }
            if next[end_row] >> end_col & 1 == 1 {
                return t + 1;
            }
            assert!(next.iter().any(|&r| r != 0), "no path");
            std::mem::swap(&mut frontier, &mut next);
        }
        unreachable!("the time loop only ends by reaching the goal")
    }
}

fn part1(input: &str) -> usize {
    BlizzardBasin::parse(input).crossing_time()
}

fn part2(input: &str) -> usize {
    BlizzardBasin::parse(input).round_trip_time()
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
        assert_eq!(part1(TEST_INPUT_2), 253);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 54);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 794);
    }
}
