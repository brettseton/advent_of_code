const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");
const TEST_INPUT_3: &str = include_str!("../input/test3.txt");

const MASK: u32 = 0x00ff_ffff;
const STEPS: u32 = 2000;
const SEQUENCES: usize = 19 * 19 * 19 * 19;

struct Secret;

impl Secret {
    fn next(n: u32) -> u32 {
        let n = (n ^ (n << 6)) & MASK;
        let n = (n ^ (n >> 5)) & MASK;
        (n ^ (n << 11)) & MASK
    }
}

#[derive(Clone, Copy)]
struct Jump {
    columns: [u32; 24],
}

impl Jump {
    fn one_step() -> Self {
        let mut columns = [0; 24];
        for (bit, column) in columns.iter_mut().enumerate() {
            *column = Secret::next(1 << bit);
        }
        Self { columns }
    }

    fn apply(&self, n: u32) -> u32 {
        let mut bits = n & MASK;
        let mut result = 0;
        while bits != 0 {
            result ^= self.columns[bits.trailing_zeros() as usize];
            bits &= bits - 1;
        }
        result
    }

    fn then(&self, other: &Self) -> Self {
        let mut columns = [0; 24];
        for (column, &first) in columns.iter_mut().zip(&self.columns) {
            *column = other.apply(first);
        }
        Self { columns }
    }

    fn power(steps: u32) -> Self {
        let mut base = Self::one_step();
        let mut result = Self {
            columns: std::array::from_fn(|bit| 1 << bit),
        };
        let mut remaining = steps;
        while remaining > 0 {
            if remaining & 1 == 1 {
                result = result.then(&base);
            }
            base = base.then(&base);
            remaining >>= 1;
        }
        result
    }
}

#[derive(Clone, Copy)]
struct Cell {
    total: u16,
    last_buyer: u16,
}

struct PriceBatch {
    prices: Vec<u8>,
}

impl PriceBatch {
    const LANES: usize = 8;

    fn fill(starts: &[u32]) -> Self {
        assert!(
            starts.len() <= Self::LANES,
            "{} buyers exceed the {} SIMD lanes",
            starts.len(),
            Self::LANES
        );
        let mut secrets = [0u32; Self::LANES];
        for (secret, &start) in secrets.iter_mut().zip(starts) {
            *secret = start & MASK;
        }
        let mut prices = vec![0u8; (STEPS as usize + 1) * Self::LANES];
        for (lane, secret) in secrets.iter().enumerate() {
            prices[lane] = (secret % 10) as u8;
        }
        for row in prices
            .as_chunks_mut::<{ Self::LANES }>()
            .0
            .iter_mut()
            .skip(1)
        {
            for (price, secret) in row.iter_mut().zip(secrets.iter_mut()) {
                *secret = Secret::next(*secret);
                *price = (*secret % 10) as u8;
            }
        }
        Self { prices }
    }

    fn key(window: &[usize; 5]) -> usize {
        let diff = |older: usize| 9 + window[older + 1] - window[older];
        diff(0) * 6859 + diff(1) * 361 + diff(2) * 19 + diff(3)
    }

    fn price(&self, lane: usize, step: usize) -> u8 {
        self.prices[step * Self::LANES + lane]
    }
}

struct Buyers(Vec<u32>);

impl Buyers {
    fn parse(input: &str) -> Self {
        Self(
            input
                .lines()
                .map(|line| line.parse::<u32>().expect("every line is a secret number"))
                .collect(),
        )
    }

    fn sum_after_steps(&self) -> i64 {
        let jump = Jump::power(STEPS);
        self.0
            .iter()
            .map(|&secret| i64::from(jump.apply(secret)))
            .sum()
    }

    fn best_sequence_total(&self) -> i32 {
        assert!(
            self.0.len() * 9 < u16::MAX as usize,
            "{} buyers could overflow a u16 banana total",
            self.0.len()
        );
        let mut cells = vec![
            Cell {
                total: 0,
                last_buyer: u16::MAX
            };
            SEQUENCES
        ];

        for (batch_index, starts) in self.0.chunks(PriceBatch::LANES).enumerate() {
            let batch = PriceBatch::fill(starts);
            for lane in 0..starts.len() {
                let buyer = u16::try_from(batch_index * PriceBatch::LANES + lane)
                    .expect("asserted below u16::MAX");
                let mut window = [0usize; 5];
                for step in 0..4 {
                    window[step + 1] = batch.price(lane, step) as usize;
                }
                for step in 4..=STEPS as usize {
                    let raw_price = batch.price(lane, step);
                    let price = usize::from(raw_price);
                    window = [window[1], window[2], window[3], window[4], price];
                    let key = PriceBatch::key(&window);
                    let cell = &mut cells[key];
                    if cell.last_buyer != buyer {
                        cell.total += u16::from(raw_price);
                        cell.last_buyer = buyer;
                    }
                }
            }
        }

        i32::from(
            cells
                .iter()
                .map(|cell| cell.total)
                .max()
                .expect("there is at least one cell"),
        )
    }
}

fn part1(input: &str) -> i64 {
    Buyers::parse(input).sum_after_steps()
}

fn part2(input: &str) -> i32 {
    Buyers::parse(input).best_sequence_total()
}

fn main() {
    println!("Part 1 test 1: {}", part1(TEST_INPUT_1));
    println!("Part 1 test 2: {}", part1(TEST_INPUT_2));

    println!("Part 2 test 1: {}", part2(TEST_INPUT_1));
    println!("Part 2 test 2: {}", part2(TEST_INPUT_2));
    println!("Part 2 test 3: {}", part2(TEST_INPUT_3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1_part1() {
        assert_eq!(part1(TEST_INPUT_1), 37_327_623);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 16_039_090_236);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 24);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 1808);
    }

    #[test]
    fn test3_part2() {
        assert_eq!(part2(TEST_INPUT_3), 23);
    }
}
