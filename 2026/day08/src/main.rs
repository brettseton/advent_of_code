const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const PART2_START_SHIFT: u64 = 100_000_000_000_000;

struct WordPass<'a> {
    seed: &'a [u8],
    start: u64,
    length: u64,
}

impl<'a> WordPass<'a> {
    fn parse(input: &'a str) -> Self {
        let mut lines = input.lines();
        let mut field = |label: &str| {
            lines
                .next()
                .and_then(|line| line.strip_prefix(label))
                .unwrap_or_else(|| panic!("expected a line starting {label:?}"))
        };
        let seed = field("Seed: ").as_bytes();
        assert!(seed.len() >= 2, "the seed needs at least two letters");
        let mut number = |label: &str| {
            let text = field(label);
            text.parse()
                .unwrap_or_else(|_| panic!("bad number {text:?} after {label:?}"))
        };
        Self {
            seed,
            start: number("Password start: "),
            length: number("Password length: "),
        }
    }

    fn shifted(mut self, shift: u64) -> Self {
        self.start += shift;
        self
    }

    fn password(&self) -> String {
        let length = usize::try_from(self.length).expect("password fits in memory");
        let mut letters = vec![0; length];
        let first = self
            .start
            .checked_sub(1)
            .expect("password start is 1-based");
        self.copy_letters(first, &mut letters);
        String::from_utf8(letters).expect("seed is text")
    }

    fn copy_letters(&self, mut position: u64, out: &mut [u8]) {
        let seed_len = u64::try_from(self.seed.len()).expect("seed length fits in u64");
        let mut done = 0;
        while done < out.len() {
            let rest = &mut out[done..];
            let copied = if position < seed_len {
                let from = usize::try_from(position).expect("position is inside the seed");
                let n = rest.len().min(self.seed.len() - from);
                rest[..n].copy_from_slice(&self.seed[from..from + n]);
                n
            } else {
                let past_seed = position - seed_len;
                let step = (8 * past_seed + 1).isqrt().div_ceil(2);
                let offset = past_seed - step * (step - 1) / 2;
                let n = rest
                    .len()
                    .min(usize::try_from(step - offset).unwrap_or(usize::MAX));
                self.copy_letters(
                    2 * step - 1 - offset - u64::try_from(n).expect("chunk length fits in u64"),
                    &mut rest[..n],
                );
                rest[..n].reverse();
                n
            };
            done += copied;
            position += copied as u64;
        }
    }
}

fn part1(input: &str) -> String {
    WordPass::parse(input).password()
}

fn part2(input: &str) -> String {
    WordPass::parse(input).shifted(PART2_START_SHIFT).password()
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
        assert_eq!(part1(TEST_INPUT_1), "dceacbed");
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), "wdkcfnrkwdfnrjcr");
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), "edebcaac");
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), "ffckrjcwdrnrjcwd");
    }
}
