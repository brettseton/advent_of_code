use std::collections::HashMap;

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Left,
    Right,
}

impl Direction {
    fn from_char(c: char) -> Option<Self> {
        match c {
            '<' => Some(Self::Left),
            '>' => Some(Self::Right),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum RockType {
    HorizontalBar,
    Plus,
    L,
    VerticalBar,
    Square,
}

impl RockType {
    const ALL: [RockType; 5] = [
        RockType::HorizontalBar,
        RockType::Plus,
        RockType::L,
        RockType::VerticalBar,
        RockType::Square,
    ];

    fn rows(self) -> &'static [u8] {
        match self {
            RockType::HorizontalBar => &[0b1111],
            RockType::Plus => &[0b010, 0b111, 0b010],
            RockType::L => &[0b111, 0b100, 0b100],
            RockType::VerticalBar => &[1, 1, 1, 1],
            RockType::Square => &[0b11, 0b11],
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct FallingRock {
    rows: [u8; 4],
    height: usize,
    bottom: usize,
}

impl FallingRock {
    fn spawn(rock_type: RockType, bottom: usize) -> Self {
        let shape = rock_type.rows();
        let mut rows = [0; 4];
        for (row, &bits) in rows.iter_mut().zip(shape) {
            *row = bits << Chamber::SPAWN_COLUMN;
        }
        Self {
            rows,
            height: shape.len(),
            bottom,
        }
    }

    fn pushed(&self, direction: Direction) -> Option<[u8; 4]> {
        let mut rows = self.rows;
        for row in rows.iter_mut() {
            match direction {
                Direction::Left if *row & 1 != 0 => return None,
                Direction::Right if *row & (1 << (Chamber::WIDTH - 1)) != 0 => return None,
                Direction::Left => *row >>= 1,
                Direction::Right => *row <<= 1,
            }
        }
        Some(rows)
    }
}

#[derive(Hash, PartialEq, Eq, Clone, Debug)]
struct State {
    rock_type: RockType,
    jet_idx: usize,
    relative_heights: [usize; Chamber::WIDTH],
}

struct Chamber {
    jets: Vec<Direction>,
    rows: Vec<u8>,
    column_tops: [usize; Chamber::WIDTH],
    jet_idx: usize,
    history: HashMap<State, (usize, usize)>,
    extra_height: usize,
}

impl Chamber {
    const WIDTH: usize = 7;
    const SPAWN_COLUMN: usize = 2;
    const SPAWN_GAP: usize = 3;
    const DEPTH_CAP: usize = 100;

    fn parse(input: &str) -> Self {
        let jets = input
            .trim()
            .chars()
            .filter_map(Direction::from_char)
            .collect();
        Self {
            jets,
            rows: Vec::new(),
            column_tops: [0; Self::WIDTH],
            jet_idx: 0,
            history: HashMap::new(),
            extra_height: 0,
        }
    }

    fn is_colliding(&self, rows: &[u8; 4], bottom: usize, height: usize) -> bool {
        rows[..height]
            .iter()
            .zip(self.rows.iter().skip(bottom))
            .any(|(&rock, &settled)| rock & settled != 0)
    }

    fn state(&self, rock_type: RockType) -> State {
        let max_height = self.rows.len();
        let relative_heights = self
            .column_tops
            .map(|top| (max_height - top).min(Self::DEPTH_CAP));
        State {
            rock_type,
            jet_idx: self.jet_idx,
            relative_heights,
        }
    }

    fn settle(&mut self, rock: &FallingRock) {
        for (offset, &bits) in rock.rows[..rock.height].iter().enumerate() {
            let y = rock.bottom + offset;
            if y >= self.rows.len() {
                self.rows.push(0);
            }
            self.rows[y] |= bits;
            for (x, top) in self.column_tops.iter_mut().enumerate() {
                if bits & (1 << x) != 0 {
                    *top = (*top).max(y + 1);
                }
            }
        }
    }

    fn drop_rock(&mut self, rock_type: RockType) {
        let mut rock = FallingRock::spawn(rock_type, self.rows.len() + Self::SPAWN_GAP);
        loop {
            let jet = self.jets[self.jet_idx];
            self.jet_idx = (self.jet_idx + 1) % self.jets.len();

            if let Some(pushed) = rock.pushed(jet)
                && !self.is_colliding(&pushed, rock.bottom, rock.height)
            {
                rock.rows = pushed;
            }

            if rock.bottom == 0 || self.is_colliding(&rock.rows, rock.bottom - 1, rock.height) {
                self.settle(&rock);
                return;
            }
            rock.bottom -= 1;
        }
    }

    fn simulate(mut self, num_rocks: usize) -> usize {
        let mut i = 0;
        while i < num_rocks {
            let rock_type = RockType::ALL[i % RockType::ALL.len()];

            if self.extra_height == 0 {
                let state = self.state(rock_type);
                if let Some(&(old_i, old_h)) = self.history.get(&state) {
                    let cycle_len = i - old_i;
                    let cycle_h = self.rows.len() - old_h;
                    let num_cycles = (num_rocks - i) / cycle_len;

                    self.extra_height = num_cycles * cycle_h;
                    i += num_cycles * cycle_len;
                } else {
                    self.history.insert(state, (i, self.rows.len()));
                }
            }

            if i >= num_rocks {
                break;
            }

            self.drop_rock(rock_type);
            i += 1;
        }

        self.rows.len() + self.extra_height
    }
}

fn part1(input: &str) -> usize {
    Chamber::parse(input).simulate(2022)
}

fn part2(input: &str) -> usize {
    Chamber::parse(input).simulate(1_000_000_000_000)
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
        assert_eq!(part1(TEST_INPUT_1), 3068);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 3191);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 1514285714288);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 1572093023267);
    }
}
