const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    const ALL: [Direction; 4] = [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ];

    fn step(self, stride: usize) -> isize {
        let stride = stride.cast_signed();
        match self {
            Direction::Up => -stride,
            Direction::Down => stride,
            Direction::Left => -1,
            Direction::Right => 1,
        }
    }

    fn along_side(self, stride: usize) -> isize {
        match self {
            Direction::Up | Direction::Down => -1,
            Direction::Left | Direction::Right => -(stride.cast_signed()),
        }
    }
}

#[derive(Debug, Default, Clone, Copy)]
struct RegionStats {
    area: usize,
    perimeter: usize,
    sides: usize,
}

struct Garden {
    plants: Vec<u8>,
    stride: usize,
}

impl Garden {
    const BORDER: u8 = 0;

    fn parse(input: &str) -> Self {
        let rows: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
        let width = rows[0].len();
        assert!(
            rows.iter().all(|row| row.len() == width),
            "every row has width {width}"
        );
        let stride = width + 2;
        let mut plants = vec![Self::BORDER; stride * (rows.len() + 2)];
        for (y, row) in rows.iter().enumerate() {
            let start = (y + 1) * stride + 1;
            plants[start..start + width].copy_from_slice(row);
        }
        Self { plants, stride }
    }

    fn at(&self, index: usize, offset: isize) -> u8 {
        self.plants[index.wrapping_add_signed(offset)]
    }

    fn is_exposed(&self, index: usize, direction: Direction) -> bool {
        self.at(index, direction.step(self.stride)) != self.plants[index]
    }

    fn is_side_start(&self, index: usize, direction: Direction) -> bool {
        let previous = index.wrapping_add_signed(direction.along_side(self.stride));
        self.plants[previous] != self.plants[index] || !self.is_exposed(previous, direction)
    }

    fn flood(&self, start: usize, label: u32, labels: &mut [u32], stack: &mut Vec<usize>) {
        let plant = self.plants[start];
        labels[start] = label;
        stack.push(start);
        while let Some(index) = stack.pop() {
            for direction in Direction::ALL {
                let next = index.wrapping_add_signed(direction.step(self.stride));
                if self.plants[next] == plant && labels[next] == 0 {
                    labels[next] = label;
                    stack.push(next);
                }
            }
        }
    }

    fn region_stats(&self) -> Vec<RegionStats> {
        let mut labels = vec![0u32; self.plants.len()];
        let mut stats = vec![RegionStats::default()];
        let mut stack = Vec::new();
        for index in 0..self.plants.len() {
            if self.plants[index] == Self::BORDER {
                continue;
            }
            if labels[index] == 0 {
                let label = u32::try_from(stats.len()).expect("region count fits in u32");
                stats.push(RegionStats::default());
                self.flood(index, label, &mut labels, &mut stack);
            }
            let region = &mut stats[labels[index] as usize];
            region.area += 1;
            for direction in Direction::ALL {
                if self.is_exposed(index, direction) {
                    region.perimeter += 1;
                    if self.is_side_start(index, direction) {
                        region.sides += 1;
                    }
                }
            }
        }
        stats.split_off(1)
    }
}

fn part1(input: &str) -> usize {
    Garden::parse(input)
        .region_stats()
        .iter()
        .map(|region| region.area * region.perimeter)
        .sum()
}

fn part2(input: &str) -> usize {
    Garden::parse(input)
        .region_stats()
        .iter()
        .map(|region| region.area * region.sides)
        .sum()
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
        assert_eq!(part1(TEST_INPUT_1), 1930);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 1_573_474);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 1206);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 966_476);
    }
}
