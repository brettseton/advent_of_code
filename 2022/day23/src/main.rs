const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const MARGIN: usize = 160;

struct Solver {
    words: usize,
    height: usize,
    elves: Vec<u64>,
    north: Vec<u64>,
    south: Vec<u64>,
    west: Vec<u64>,
    east: Vec<u64>,
    conflict: Vec<u64>,
    first_row: usize,
    last_row: usize,
    first_word: usize,
    last_word: usize,
}

impl Solver {
    fn parse(input: &str) -> Self {
        let lines: Vec<&str> = input.lines().collect();
        let width = lines.iter().map(|line| line.len()).max().unwrap_or(0);
        let words = (width + 2 * MARGIN).div_ceil(64);
        let height = lines.len() + 2 * MARGIN;
        let mut elves = vec![0u64; words * height];
        for (y, line) in lines.iter().enumerate() {
            for (x, c) in line.bytes().enumerate() {
                if c == b'#' {
                    let bit = x + MARGIN;
                    elves[(y + MARGIN) * words + bit / 64] |= 1 << (bit % 64);
                }
            }
        }
        let size = elves.len();
        Self {
            words,
            height,
            elves,
            north: vec![0; size],
            south: vec![0; size],
            west: vec![0; size],
            east: vec![0; size],
            conflict: vec![0; size],
            first_row: MARGIN,
            last_row: MARGIN + lines.len() - 1,
            first_word: MARGIN / 64,
            last_word: (MARGIN + width - 1) / 64,
        }
    }

    #[inline]
    fn shift_in(rows: &[u64], base: usize, word: usize) -> (u64, u64) {
        let cur = rows[base + word];
        let prev = rows[base + word - 1];
        let next = rows[base + word + 1];
        ((cur << 1) | (prev >> 63), (cur >> 1) | (next << 63))
    }

    #[inline]
    fn from_west(rows: &[u64], base: usize, word: usize) -> u64 {
        Self::shift_in(rows, base, word).0
    }

    #[inline]
    fn from_east(rows: &[u64], base: usize, word: usize) -> u64 {
        Self::shift_in(rows, base, word).1
    }

    fn propose(&mut self, round: usize) {
        for y in self.first_row - 1..=self.last_row + 1 {
            let above = (y - 1) * self.words;
            let here = y * self.words;
            let below = (y + 1) * self.words;
            for w in self.first_word - 1..=self.last_word + 1 {
                let a = self.elves[above + w];
                let b = self.elves[here + w];
                let c = self.elves[below + w];
                let (al, ar) = Self::shift_in(&self.elves, above, w);
                let (bl, br) = Self::shift_in(&self.elves, here, w);
                let (cl, cr) = Self::shift_in(&self.elves, below, w);
                let blocked = [a | al | ar, c | cl | cr, al | bl | cl, ar | br | cr];
                let mut remaining = b & (blocked[0] | blocked[1] | bl | br);
                let mut chosen = [0u64; 4];
                for step in 0..4 {
                    let dir = (round + step) % 4;
                    let proposing = remaining & !blocked[dir];
                    chosen[dir] = proposing;
                    remaining &= !proposing;
                }
                self.north[here + w] = chosen[0];
                self.south[here + w] = chosen[1];
                self.west[here + w] = chosen[2];
                self.east[here + w] = chosen[3];
            }
        }
    }

    fn find_conflicts(&mut self) {
        for t in self.first_row - 1..=self.last_row + 1 {
            let here = t * self.words;
            let above = (t - 1) * self.words;
            let below = (t + 1) * self.words;
            for w in self.first_word - 1..=self.last_word + 1 {
                let from_north = self.north[below + w];
                let from_south = self.south[above + w];
                let from_east_side = Self::from_east(&self.west, here, w);
                let from_west_side = Self::from_west(&self.east, here, w);
                self.conflict[here + w] =
                    (from_north & from_south) | (from_east_side & from_west_side);
            }
        }
    }

    fn apply(&mut self) -> bool {
        let mut moved = 0u64;
        for t in self.first_row - 1..=self.last_row + 1 {
            let here = t * self.words;
            let above = (t - 1) * self.words;
            let below = (t + 1) * self.words;
            for w in self.first_word - 1..=self.last_word + 1 {
                let free = !self.conflict[here + w];
                let arriving = (self.north[below + w]
                    | self.south[above + w]
                    | Self::from_east(&self.west, here, w)
                    | Self::from_west(&self.east, here, w))
                    & free;
                let leaving = (self.north[here + w] & !self.conflict[above + w])
                    | (self.south[here + w] & !self.conflict[below + w])
                    | (self.west[here + w] & !Self::from_west(&self.conflict, here, w))
                    | (self.east[here + w] & !Self::from_east(&self.conflict, here, w));
                moved |= leaving;
                self.elves[here + w] = (self.elves[here + w] & !leaving) | arriving;
            }
        }
        moved != 0
    }

    fn grow_bounds(&mut self) {
        let rows = self.first_row..=self.last_row;
        let row_has_elf = |solver: &Self, y: usize| {
            solver.elves[y * solver.words..(y + 1) * solver.words]
                .iter()
                .any(|&word| word != 0)
        };
        let word_has_elf = |solver: &Self, w: usize| {
            rows.clone()
                .any(|y| solver.elves[y * solver.words + w] != 0)
        };
        if word_has_elf(self, self.first_word - 1) {
            self.first_word -= 1;
        }
        if word_has_elf(self, self.last_word + 1) {
            self.last_word += 1;
        }
        if row_has_elf(self, self.first_row - 1) {
            self.first_row -= 1;
        }
        if row_has_elf(self, self.last_row + 1) {
            self.last_row += 1;
        }
        assert!(
            self.first_row > 1 && self.last_row + 2 < self.height,
            "elves reached the row margin: rows {}..={} of {}",
            self.first_row,
            self.last_row,
            self.height
        );
        assert!(
            self.first_word > 1 && self.last_word + 2 < self.words,
            "elves reached the column margin: words {}..={} of {}",
            self.first_word,
            self.last_word,
            self.words
        );
    }

    fn simulate_round(&mut self, round: usize) -> bool {
        self.propose(round);
        self.find_conflicts();
        let moved = self.apply();
        self.grow_bounds();
        moved
    }

    fn empty_tiles_after(mut self, rounds: usize) -> usize {
        for round in 0..rounds {
            self.simulate_round(round);
        }
        self.empty_tiles()
    }

    fn first_still_round(mut self) -> usize {
        let mut round = 0;
        while self.simulate_round(round) {
            round += 1;
        }
        round + 1
    }

    fn empty_tiles(&self) -> usize {
        let mut count = 0usize;
        let mut min_bit = usize::MAX;
        let mut max_bit = 0usize;
        let mut min_row = usize::MAX;
        let mut max_row = 0usize;
        for y in 0..self.height {
            let row = &self.elves[y * self.words..(y + 1) * self.words];
            if row.iter().all(|&word| word == 0) {
                continue;
            }
            min_row = min_row.min(y);
            max_row = max_row.max(y);
            for (w, &word) in row.iter().enumerate() {
                if word != 0 {
                    count += word.count_ones() as usize;
                    min_bit = min_bit.min(w * 64 + word.trailing_zeros() as usize);
                    max_bit = max_bit.max(w * 64 + 63 - word.leading_zeros() as usize);
                }
            }
        }
        (max_bit - min_bit + 1) * (max_row - min_row + 1) - count
    }
}

fn part1(input: &str) -> usize {
    Solver::parse(input).empty_tiles_after(10)
}

fn part2(input: &str) -> usize {
    Solver::parse(input).first_still_round()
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
        assert_eq!(part1(TEST_INPUT_1), 110);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 3689);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 20);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 965);
    }
}
