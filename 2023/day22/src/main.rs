use std::collections::VecDeque;

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

#[derive(Debug, Clone)]
struct Brick {
    start_point: Point3D,
    end_point: Point3D,
}

impl Brick {
    fn parse(input: &str) -> Self {
        let (start, end) = input.split_once('~').expect("brick ends");
        Self {
            start_point: Point3D::parse(start),
            end_point: Point3D::parse(end),
        }
    }

    fn x_range(&self) -> std::ops::RangeInclusive<usize> {
        self.start_point.x.min(self.end_point.x)..=self.start_point.x.max(self.end_point.x)
    }

    fn y_range(&self) -> std::ops::RangeInclusive<usize> {
        self.start_point.y.min(self.end_point.y)..=self.start_point.y.max(self.end_point.y)
    }

    fn min_z(&self) -> usize {
        self.start_point.z.min(self.end_point.z)
    }

    fn max_z(&self) -> usize {
        self.start_point.z.max(self.end_point.z)
    }

    fn height(&self) -> usize {
        self.max_z() - self.min_z() + 1
    }
}

#[derive(Debug, Clone)]
struct Point3D {
    x: usize,
    y: usize,
    z: usize,
}

impl Point3D {
    fn parse(input: &str) -> Self {
        let mut coords = input
            .split(',')
            .map(|c| c.trim().parse().expect("coordinate is a number"));
        let point = Self {
            x: coords.next().expect("point has three coordinates"),
            y: coords.next().expect("point has three coordinates"),
            z: coords.next().expect("point has three coordinates"),
        };
        assert!(coords.next().is_none(), "bad point {input:?}");
        point
    }
}

struct BrickStack {
    bricks: Vec<Brick>,
}

impl BrickStack {
    fn parse(input: &str) -> Self {
        let bricks = input.lines().map(Brick::parse).collect();

        Self { bricks }
    }

    fn get_disintegration_count_and_fallen_sum(&self) -> (usize, usize) {
        let mut bricks = self.bricks.clone();
        bricks.sort_by_key(Brick::min_z);

        let max_x = bricks.iter().map(|b| *b.x_range().end()).max().unwrap_or(0);
        let max_y = bricks.iter().map(|b| *b.y_range().end()).max().unwrap_or(0);

        let width = max_x + 1;
        let mut height_map = vec![(0, None); width * (max_y + 1)];
        let mut supported_by_edges: Vec<usize> = Vec::with_capacity(bricks.len() * 2);
        let mut supported_by_start: Vec<usize> = Vec::with_capacity(bricks.len() + 1);

        for (i, b) in bricks.iter().enumerate() {
            let x_range = b.x_range();
            let y_range = b.y_range();
            let height = b.height();

            let mut max_h = 0;
            for y in y_range.clone() {
                for x in x_range.clone() {
                    max_h = max_h.max(height_map[y * width + x].0);
                }
            }

            let new_top_h = max_h + height;
            let edges_start = supported_by_edges.len();
            supported_by_start.push(edges_start);
            for y in y_range {
                for x in x_range.clone() {
                    if let (h, Some(prev_idx)) = height_map[y * width + x]
                        && h == max_h
                        && !supported_by_edges[edges_start..].contains(&prev_idx)
                    {
                        supported_by_edges.push(prev_idx);
                    }
                    height_map[y * width + x] = (new_top_h, Some(i));
                }
            }
        }

        supported_by_start.push(supported_by_edges.len());
        let supported_by_len = |i: usize| supported_by_start[i + 1] - supported_by_start[i];

        let mut supports_start = vec![0; bricks.len() + 1];
        for &prev_idx in &supported_by_edges {
            supports_start[prev_idx + 1] += 1;
        }
        for i in 0..bricks.len() {
            supports_start[i + 1] += supports_start[i];
        }
        let mut supports_edges = vec![0; supported_by_edges.len()];
        let mut fill = supports_start.clone();
        for i in 0..bricks.len() {
            for &prev_idx in &supported_by_edges[supported_by_start[i]..supported_by_start[i + 1]] {
                supports_edges[fill[prev_idx]] = i;
                fill[prev_idx] += 1;
            }
        }
        let supports = |i: usize| &supports_edges[supports_start[i]..supports_start[i + 1]];

        let mut can_disintegrate_count = 0;
        for i in 0..bricks.len() {
            if supports(i)
                .iter()
                .all(|&supported_idx| supported_by_len(supported_idx) > 1)
            {
                can_disintegrate_count += 1;
            }
        }

        let mut fallen_sum = 0;
        let mut q = VecDeque::new();
        let mut removed_supports = vec![0; bricks.len()];
        for i in 0..bricks.len() {
            q.push_back(i);

            removed_supports.fill(0);
            let mut fallen_count = 0;

            while let Some(curr) = q.pop_front() {
                for &next in supports(curr) {
                    removed_supports[next] += 1;
                    if removed_supports[next] == supported_by_len(next) {
                        fallen_count += 1;
                        q.push_back(next);
                    }
                }
            }
            fallen_sum += fallen_count;
        }

        (can_disintegrate_count, fallen_sum)
    }
}

fn part1(input: &str) -> usize {
    BrickStack::parse(input)
        .get_disintegration_count_and_fallen_sum()
        .0
}

fn part2(input: &str) -> usize {
    BrickStack::parse(input)
        .get_disintegration_count_and_fallen_sum()
        .1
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
        assert_eq!(part1(TEST_INPUT_1), 5);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 492);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 7);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 86556);
    }
}
