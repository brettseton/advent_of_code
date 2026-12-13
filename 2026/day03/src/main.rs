const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const MAX_SIDE: usize = 192;
const WINDOW_SPILL_WORDS: usize = 1;
const WORDS: usize = MAX_SIDE.div_ceil(64) + WINDOW_SPILL_WORDS;

#[derive(Clone, Copy, Default)]
struct Line([u64; WORDS]);

impl Line {
    fn plant(&mut self, at: usize) {
        self.0[at / 64] |= 1 << (at % 64);
    }

    fn window(&self, start: usize) -> u64 {
        let (word, shift) = (start / 64, start % 64);
        (self.0[word] >> shift) | ((self.0[word + 1] << 1) << (63 - shift))
    }
}

struct Forest {
    width: usize,
    height: usize,
    trees: Vec<(usize, usize)>,
    rows: Vec<Line>,
    columns: Vec<Line>,
    diagonals: Vec<Line>,
}

impl Forest {
    fn parse(input: &str) -> Self {
        let bytes = input.as_bytes();
        let width = input.find('\n').unwrap_or(bytes.len());
        let height = (bytes.len() + 1) / (width + 1);
        assert!(
            width <= MAX_SIDE && height <= MAX_SIDE,
            "map is {width}x{height}, larger than {MAX_SIDE}"
        );
        let mut forest = Self {
            width,
            height,
            trees: Vec::new(),
            rows: vec![Line::default(); height],
            columns: vec![Line::default(); width],
            diagonals: vec![Line::default(); (width + height).saturating_sub(1)],
        };
        let stride = width + 1;
        for (at, &b) in bytes.iter().enumerate() {
            match b {
                b'#' => forest.plant(at / stride, at % stride),
                b'\n' => assert_eq!(at % stride, width, "line {} is ragged", at / stride),
                _ => {}
            }
        }
        forest
    }

    fn count_squares(&self, rotation: Rotation) -> usize {
        self.trees
            .iter()
            .map(|&(row, col)| {
                (0..=rotation.largest_drop(self.max_drop(row, col)))
                    .map(|drop| self.squares_from(row, col, drop))
                    .sum::<usize>()
            })
            .sum()
    }

    fn plant(&mut self, row: usize, col: usize) {
        let diagonal = self.diagonal_index(row, col);
        self.trees.push((row, col));
        self.rows[row].plant(col);
        self.columns[col].plant(row);
        self.diagonals[diagonal].plant(row);
    }

    fn max_drop(&self, row: usize, col: usize) -> usize {
        let side_column_on_map = col;
        let edge_end_has_row_below = self.height.saturating_sub(row + 2);
        side_column_on_map.min(edge_end_has_row_below)
    }

    fn diagonal_index(&self, row: usize, col: usize) -> usize {
        col + self.height - 1 - row
    }

    fn squares_from(&self, row: usize, col: usize, drop: usize) -> usize {
        let edge_end = &self.rows[row + drop];
        let side = &self.columns[col - drop];
        let far = &self.diagonals[self.diagonal_index(row + drop, col - drop)];
        let max_run = (self.width - 1 - col).min(self.height - 1 - row - drop);
        (1..=max_run)
            .step_by(64)
            .map(|run| {
                let corners = edge_end.window(col + run)
                    & side.window(row + run)
                    & far.window(row + drop + run);
                corners.count_ones() as usize
            })
            .sum()
    }
}

#[derive(Clone, Copy)]
enum Rotation {
    GridAligned,
    Any,
}

impl Rotation {
    fn largest_drop(self, max_drop: usize) -> usize {
        match self {
            Self::GridAligned => 0,
            Self::Any => max_drop,
        }
    }
}

fn part1(input: &str) -> usize {
    Forest::parse(input).count_squares(Rotation::GridAligned)
}

fn part2(input: &str) -> usize {
    Forest::parse(input).count_squares(Rotation::Any)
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
        assert_eq!(part1(TEST_INPUT_1), 30);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 285);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 50);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 912);
    }
}
