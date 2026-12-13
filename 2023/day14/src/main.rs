use std::collections::HashMap;

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const SPIN_CYCLES: usize = 1_000_000_000;

struct Segment {
    low: u32,
    len: u32,
}

impl Segment {
    fn bits(count: u32) -> u128 {
        if count == u128::BITS {
            u128::MAX
        } else {
            (1u128 << count) - 1
        }
    }

    fn mask(&self) -> u128 {
        Self::bits(self.len) << self.low
    }

    fn packed_west(&self, count: u32) -> u128 {
        Self::bits(count) << self.low
    }

    fn packed_east(&self, count: u32) -> u128 {
        Self::bits(count) << (self.low + self.len - count)
    }
}

struct Platform {
    cubes: Vec<u128>,
    rocks: Vec<u128>,
    segments: Vec<Vec<Segment>>,
    height: usize,
}

impl Platform {
    fn parse(input: &str) -> Self {
        let width = input.lines().next().expect("first row").len();
        assert!(
            width <= u128::BITS as usize,
            "platform width {width} must fit in a u128 row"
        );

        let mut cubes = Vec::new();
        let mut rocks = Vec::new();
        for line in input.lines() {
            assert_eq!(line.len(), width, "every row has the same width");
            let mut cube_row = 0u128;
            let mut rock_row = 0u128;
            for (x, c) in line.bytes().enumerate() {
                match c {
                    b'#' => cube_row |= 1 << x,
                    b'O' => rock_row |= 1 << x,
                    b'.' => (),
                    other => panic!("invalid cell {}", other as char),
                }
            }
            cubes.push(cube_row);
            rocks.push(rock_row);
        }

        let segments = cubes
            .iter()
            .map(|&cube_row| {
                Self::segments_of(
                    cube_row,
                    u32::try_from(width).expect("row width fits in a u32 bitmask"),
                )
            })
            .collect();
        let height = cubes.len();
        Self {
            cubes,
            rocks,
            segments,
            height,
        }
    }

    fn segments_of(cube_row: u128, width: u32) -> Vec<Segment> {
        let mut segments = Vec::new();
        let mut start = 0;
        for x in 0..=width {
            let blocked = x == width || (cube_row >> x) & 1 == 1;
            if blocked {
                if x > start {
                    segments.push(Segment {
                        low: start,
                        len: x - start,
                    });
                }
                start = x + 1;
            }
        }
        segments
    }

    fn load_after_north_tilt(&mut self) -> usize {
        self.tilt_north();
        self.get_load()
    }

    fn get_load(&self) -> usize {
        self.rocks
            .iter()
            .enumerate()
            .map(|(y, row)| (self.height - y) * row.count_ones() as usize)
            .sum()
    }

    fn load_after_cycles(&mut self, cycles: usize) -> usize {
        let mut first_seen: HashMap<Vec<u128>, usize> = HashMap::new();
        let mut history: Vec<Vec<u128>> = Vec::new();

        for done in 0..cycles {
            if let Some(&first) = first_seen.get(&self.rocks) {
                let period = done - first;
                self.rocks = history.swap_remove(first + (cycles - first) % period);
                return self.get_load();
            }
            first_seen.insert(self.rocks.clone(), done);
            history.push(self.rocks.clone());
            self.cycle();
        }

        self.get_load()
    }

    fn cycle(&mut self) {
        self.tilt_north();
        self.tilt_west();
        self.tilt_south();
        self.tilt_east();
    }

    fn tilt_north(&mut self) {
        for y in 1..self.height {
            let mut row = y;
            while row > 0 {
                let blocked = self.rocks[row - 1] | self.cubes[row - 1];
                let movable = self.rocks[row] & !blocked;
                if movable == 0 {
                    break;
                }
                self.rocks[row - 1] |= movable;
                self.rocks[row] &= !movable;
                row -= 1;
            }
        }
    }

    fn tilt_south(&mut self) {
        for y in (0..self.height - 1).rev() {
            let mut row = y;
            while row + 1 < self.height {
                let blocked = self.rocks[row + 1] | self.cubes[row + 1];
                let movable = self.rocks[row] & !blocked;
                if movable == 0 {
                    break;
                }
                self.rocks[row + 1] |= movable;
                self.rocks[row] &= !movable;
                row += 1;
            }
        }
    }

    fn tilt_west(&mut self) {
        for (rock_row, segments) in self.rocks.iter_mut().zip(&self.segments) {
            let mut packed = 0;
            for segment in segments {
                packed |= segment.packed_west((*rock_row & segment.mask()).count_ones());
            }
            *rock_row = packed;
        }
    }

    fn tilt_east(&mut self) {
        for (rock_row, segments) in self.rocks.iter_mut().zip(&self.segments) {
            let mut packed = 0;
            for segment in segments {
                packed |= segment.packed_east((*rock_row & segment.mask()).count_ones());
            }
            *rock_row = packed;
        }
    }
}

fn part1(input: &str) -> usize {
    Platform::parse(input).load_after_north_tilt()
}

fn part2(input: &str) -> usize {
    Platform::parse(input).load_after_cycles(SPIN_CYCLES)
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
        assert_eq!(part1(TEST_INPUT_1), 136);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 106_186);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 64);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 106_390);
    }
}
