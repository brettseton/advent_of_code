const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

#[derive(Clone, Copy)]
enum Tiling {
    Single,
    Infinite,
}

struct Garden {
    open: Vec<bool>,
    stride: usize,
    width: usize,
    height: usize,
    start: (usize, usize),
}

impl Garden {
    const DIRECT_LIMIT: usize = 1000;

    fn parse(input: &str) -> Self {
        let width = input.lines().next().expect("rows").len();
        let height = input.lines().count();
        let stride = width + 1;
        let mut open = vec![false; stride * (height + 1)];
        let mut start = None;
        for (y, line) in input.lines().enumerate() {
            assert_eq!(
                line.len(),
                width,
                "row {y} has the same width as the first row"
            );
            for (x, tile) in line.bytes().enumerate() {
                open[y * stride + x] = tile != b'#';
                if tile == b'S' {
                    start = Some((x, y));
                }
            }
        }
        Self {
            open,
            stride,
            width,
            height,
            start: start.expect("start tile"),
        }
    }

    fn axis_lookup(size: usize, start: usize, max_steps: usize, tiling: Tiling) -> Vec<usize> {
        let shift = size * max_steps.div_ceil(size) + start;
        (0..=2 * max_steps)
            .map(|offset| match tiling {
                Tiling::Infinite => (offset + shift - max_steps) % size,
                Tiling::Single => (offset + start)
                    .checked_sub(max_steps)
                    .filter(|&cell| cell < size)
                    .unwrap_or(size),
            })
            .collect()
    }

    fn distance_histogram(&self, max_steps: usize, tiling: Tiling) -> Vec<usize> {
        let side = 2 * max_steps + 1;
        let columns = Self::axis_lookup(self.width, self.start.0, max_steps, tiling);
        let rows = Self::axis_lookup(self.height, self.start.1, max_steps, tiling);

        let mut visited = vec![false; side * side];
        let mut histogram = vec![0; max_steps + 1];
        let mut frontier = vec![(max_steps, max_steps)];
        let mut next = Vec::new();
        visited[max_steps * side + max_steps] = true;
        histogram[0] = 1;

        for count in histogram.iter_mut().skip(1) {
            for &(x, y) in &frontier {
                for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                    let slot = ny * side + nx;
                    if !visited[slot] && self.open[rows[ny] * self.stride + columns[nx]] {
                        visited[slot] = true;
                        next.push((nx, ny));
                    }
                }
            }
            *count = next.len();
            std::mem::swap(&mut frontier, &mut next);
            next.clear();
        }
        histogram
    }

    fn reachable(&self, steps: usize) -> usize {
        Self::report(&self.distance_histogram(steps, Tiling::Single), steps)
    }

    fn reachable_infinite(&self, steps: usize) -> usize {
        if steps <= Self::DIRECT_LIMIT {
            return Self::report(&self.distance_histogram(steps, Tiling::Infinite), steps);
        }

        let x_max = steps / self.width;
        let rem = steps % self.width;

        let step_counts = [rem, self.width * 2 + rem, self.width * 4 + rem];
        let histogram = self.distance_histogram(step_counts[2], Tiling::Infinite);
        let y = step_counts.map(|steps| Self::report(&histogram, steps));

        let c = y[0];
        let a = (y[2] - 2 * y[1] + c) / 8;
        let b = (y[1] - 4 * a - c) / 2;

        a * x_max * x_max + b * x_max + c
    }

    fn report(histogram: &[usize], steps: usize) -> usize {
        let mut even_count = 0;
        let mut odd_count = 0;
        for (distance, &count) in histogram[..=steps].iter().enumerate() {
            if distance % 2 == 0 {
                even_count += count;
            } else {
                odd_count += count;
            }
        }
        if steps % 2 == 1 {
            odd_count
        } else {
            even_count
        }
    }
}

fn part1(input: &str, steps: usize) -> usize {
    Garden::parse(input).reachable(steps)
}

fn part2(input: &str, steps: usize) -> usize {
    Garden::parse(input).reachable_infinite(steps)
}

fn main() {
    println!("Part 1 test 1: {}", part1(TEST_INPUT_1, 6));
    println!("Part 1 test 2: {}", part1(TEST_INPUT_2, 64));

    println!("Part 2 test 1: {}", part2(TEST_INPUT_1, 500));
    println!("Part 2 test 2: {}", part2(TEST_INPUT_2, 26_501_365));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1_part1() {
        assert_eq!(part1(TEST_INPUT_1, 6), 16);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2, 64), 3788);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1, 500), 167_004);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2, 26_501_365), 631_357_596_621_921);
    }
}
