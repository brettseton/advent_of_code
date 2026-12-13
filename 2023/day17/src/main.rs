const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

#[derive(Clone, Copy)]
enum Axis {
    Horizontal,
    Vertical,
}

impl Axis {
    fn turn(self) -> Axis {
        match self {
            Axis::Horizontal => Axis::Vertical,
            Axis::Vertical => Axis::Horizontal,
        }
    }
}

struct HeatMap {
    loss: Vec<usize>,
    width: usize,
    height: usize,
}

impl HeatMap {
    const BUCKETS: usize = 128;

    fn parse(input: &str) -> HeatMap {
        let width = input.lines().next().map_or(0, str::len);
        let mut loss = Vec::with_capacity(input.len());
        loss.extend(
            input
                .lines()
                .flat_map(str::bytes)
                .map(|digit| usize::from(digit - b'0')),
        );
        let height = loss.len() / width;
        HeatMap {
            loss,
            width,
            height,
        }
    }

    fn step(&self, cell: usize, axis: Axis, forward: bool) -> Option<usize> {
        let (x, y) = (cell % self.width, cell / self.width);
        match (axis, forward) {
            (Axis::Horizontal, true) => (x + 1 < self.width).then(|| cell + 1),
            (Axis::Horizontal, false) => (x > 0).then(|| cell - 1),
            (Axis::Vertical, true) => (y + 1 < self.height).then(|| cell + self.width),
            (Axis::Vertical, false) => (y > 0).then(|| cell - self.width),
        }
    }

    fn slot(cell: usize, axis: Axis) -> usize {
        cell * 2 + axis as usize
    }

    fn least_heat_loss(&self, min_run: usize, max_run: usize) -> usize {
        assert!(
            max_run * 9 < HeatMap::BUCKETS,
            "a run can outrun the bucket ring"
        );
        let target = self.loss.len() - 1;
        let mut best = vec![usize::MAX; self.loss.len() * 2];
        let mut buckets = vec![Vec::new(); HeatMap::BUCKETS];
        for axis in [Axis::Horizontal, Axis::Vertical] {
            best[HeatMap::slot(0, axis)] = 0;
            buckets[0].push((0, axis));
        }

        for heat in 0.. {
            let mut bucket = std::mem::take(&mut buckets[heat % HeatMap::BUCKETS]);
            for &(cell, axis) in &bucket {
                if cell == target {
                    return heat;
                }
                if heat > best[HeatMap::slot(cell, axis)] {
                    continue;
                }
                let axis = axis.turn();
                for forward in [true, false] {
                    let mut heat = heat;
                    let mut current = cell;
                    for run in 1..=max_run {
                        let Some(next) = self.step(current, axis, forward) else {
                            break;
                        };
                        heat += self.loss[next];
                        current = next;
                        let slot = HeatMap::slot(next, axis);
                        if run >= min_run && heat < best[slot] {
                            best[slot] = heat;
                            buckets[heat % HeatMap::BUCKETS].push((next, axis));
                        }
                    }
                }
            }
            bucket.clear();
            buckets[heat % HeatMap::BUCKETS] = bucket;
        }

        unreachable!("the bottom-right block is always reachable");
    }
}

fn part1(input: &str) -> usize {
    HeatMap::parse(input).least_heat_loss(1, 3)
}

fn part2(input: &str) -> usize {
    HeatMap::parse(input).least_heat_loss(4, 10)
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
        assert_eq!(part1(TEST_INPUT_1), 102);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 1260);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 94);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 1416);
    }
}
