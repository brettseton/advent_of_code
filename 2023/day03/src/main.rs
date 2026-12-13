const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

#[derive(Clone, Copy, Default)]
struct Star {
    numbers: u32,
    product: u32,
}

struct Schematic {
    part_sum: u32,
    gear_ratio_sum: u32,
}

impl Schematic {
    fn parse(input: &str) -> Self {
        let width = input.lines().next().expect("first line").len();
        let height = input.lines().count();
        let stride = width + 2;
        let mut padded = vec![b'.'; stride * (height + 2)];
        for (y, line) in input.lines().enumerate() {
            assert_eq!(
                line.len(),
                width,
                "row {y} has the same width as the first row"
            );
            let start = (y + 1) * stride + 1;
            padded[start..start + width].copy_from_slice(line.as_bytes());
        }

        let mut gears = vec![Star::default(); padded.len()];
        let mut part_sum = 0;
        for y in 1..=height {
            let mut x = 1;
            while x <= width {
                let start = y * stride + x;
                if !padded[start].is_ascii_digit() {
                    x += 1;
                    continue;
                }
                let length = padded[start..]
                    .iter()
                    .take_while(|byte| byte.is_ascii_digit())
                    .count();
                let value = padded[start..start + length]
                    .iter()
                    .fold(0u32, |value, digit| value * 10 + u32::from(digit - b'0'));
                part_sum +=
                    Self::claim_neighbors(&padded, &mut gears, stride, start, length, value);
                x += length;
            }
        }

        let gear_ratio_sum = gears
            .iter()
            .filter(|star| star.numbers > 1)
            .map(|star| star.product)
            .sum();
        Self {
            part_sum,
            gear_ratio_sum,
        }
    }

    fn part_sum(&self) -> u32 {
        self.part_sum
    }

    fn gear_ratio_sum(&self) -> u32 {
        self.gear_ratio_sum
    }

    fn claim_neighbors(
        padded: &[u8],
        gears: &mut [Star],
        stride: usize,
        start: usize,
        length: usize,
        value: u32,
    ) -> u32 {
        let mut is_part = false;
        for row in [start - stride, start, start + stride] {
            for index in (row - 1)..=(row + length) {
                match padded[index] {
                    b'.' | b'0'..=b'9' => {}
                    b'*' => {
                        is_part = true;
                        let star = &mut gears[index];
                        star.product = if star.numbers == 0 {
                            value
                        } else {
                            star.product * value
                        };
                        star.numbers += 1;
                    }
                    _ => is_part = true,
                }
            }
        }
        if is_part { value } else { 0 }
    }
}

fn part1(input: &str) -> u32 {
    Schematic::parse(input).part_sum()
}

fn part2(input: &str) -> u32 {
    Schematic::parse(input).gear_ratio_sum()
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
        assert_eq!(part1(TEST_INPUT_1), 4361);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 521_515);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 467_835);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 69_527_306);
    }
}
