const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const CYCLE_LEN: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    const ALL: [Color; CYCLE_LEN] = [
        Color::Red,
        Color::Orange,
        Color::Yellow,
        Color::Green,
        Color::Blue,
        Color::Violet,
    ];

    fn from_code(code: u8) -> Option<Self> {
        match code {
            b'r' => Some(Color::Red),
            b'o' => Some(Color::Orange),
            b'y' => Some(Color::Yellow),
            b'g' => Some(Color::Green),
            b'b' => Some(Color::Blue),
            b'v' => Some(Color::Violet),
            _ => None,
        }
    }

    fn code(self) -> u8 {
        match self {
            Color::Red => b'r',
            Color::Orange => b'o',
            Color::Yellow => b'y',
            Color::Green => b'g',
            Color::Blue => b'b',
            Color::Violet => b'v',
        }
    }

    fn offset(self) -> usize {
        match self {
            Color::Red => 0,
            Color::Orange => 1,
            Color::Yellow => 2,
            Color::Green => 3,
            Color::Blue => 4,
            Color::Violet => 5,
        }
    }

    /// Steps to the next waypoint of `to`. A repeat of the current color travels a full cycle.
    fn distance_to(self, to: Color) -> usize {
        Self::offset_distance(self.offset(), to.offset())
    }

    /// `distance_to` on raw offsets. Part 1's walk calls this directly: folding over `Color` measured ~12% slower.
    fn offset_distance(from: usize, to: usize) -> usize {
        (to + CYCLE_LEN - from - 1) % CYCLE_LEN + 1
    }
}

/// The program's raw bytes. Bytes that aren't color codes, such as the trailing newline, are skipped.
struct Program<'a>(&'a [u8]);

impl<'a> Program<'a> {
    fn parse(input: &'a str) -> Self {
        Self(input.as_bytes())
    }

    fn distance_from(&self, start: Color) -> usize {
        let (_, total) = self
            .0
            .iter()
            .filter_map(|&code| Color::from_code(code))
            .map(Color::offset)
            .fold((start.offset(), 0), |(at, total), to| {
                (to, total + Color::offset_distance(at, to))
            });
        total
    }

    /// Counting into `u8` lanes lets the compiler vectorize 16 bytes at a time instead of 2.
    /// A chunk of 255 bytes can't overflow a `u8`.
    fn count(&self, color: Color) -> usize {
        let code = color.code();
        self.0
            .chunks(usize::from(u8::MAX))
            .map(|chunk| usize::from(chunk.iter().map(|&b| u8::from(b == code)).sum::<u8>()))
            .sum()
    }

    fn pool(&self) -> InstructionPool {
        InstructionPool {
            counts: Color::ALL.map(|color| self.count(color)),
        }
    }
}

/// The program's instructions as a multiset: how many of each color there are.
struct InstructionPool {
    counts: [usize; CYCLE_LEN],
}

impl InstructionPool {
    /// Always choosing the furthest instruction visits each color once, walking the cycle backwards.
    /// Repeats of the current color go first (a full cycle each). Once it runs out, the furthest
    /// waypoint is the color just behind it, and the robot never needs to return to an emptied color.
    fn greedy_distance_from(&self, start: Color) -> usize {
        let mut at = start;
        let mut total = 0;
        for steps_back in 0..CYCLE_LEN {
            let to = Color::ALL[(start.offset() + CYCLE_LEN - steps_back) % CYCLE_LEN];
            let count = self.counts[to.offset()];
            if count > 0 {
                total += at.distance_to(to) + CYCLE_LEN * (count - 1);
                at = to;
            }
        }
        total
    }
}

fn part1(input: &str) -> usize {
    Program::parse(input).distance_from(Color::Red)
}

fn part2(input: &str) -> usize {
    Program::parse(input)
        .pool()
        .greedy_distance_from(Color::Red)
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
        assert_eq!(part1(TEST_INPUT_1), 16);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 3697);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 25);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 6109);
    }
}
