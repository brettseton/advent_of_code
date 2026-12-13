use std::collections::{HashSet, VecDeque};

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
        let coords: Vec<&str> = input.split(',').collect();
        assert_eq!(coords.len(), 3, "bad point {input:?}");

        Self {
            x: coords[0].trim().parse().unwrap(),
            y: coords[1].trim().parse().unwrap(),
            z: coords[2].trim().parse().unwrap(),
        }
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
        bricks.sort_by_key(|b| b.min_z());

        let max_x = bricks.iter().map(|b| *b.x_range().end()).max().unwrap_or(0);
        let max_y = bricks.iter().map(|b| *b.y_range().end()).max().unwrap_or(0);

        let mut height_map = vec![vec![(0, None); max_x + 1]; max_y + 1];
        let mut supported_by: Vec<HashSet<usize>> = vec![HashSet::new(); bricks.len()];
        let mut supports: Vec<HashSet<usize>> = vec![HashSet::new(); bricks.len()];

        for i in 0..bricks.len() {
            let b = &bricks[i];
            let x_range = b.x_range();
            let y_range = b.y_range();
            let height = b.height();

            let mut max_h = 0;
            for y in y_range.clone() {
                for x in x_range.clone() {
                    max_h = max_h.max(height_map[y][x].0);
                }
            }

            let new_top_h = max_h + height;
            for y in y_range {
                for x in x_range.clone() {
                    if let (h, Some(prev_idx)) = height_map[y][x]
                        && h == max_h
                    {
                        supported_by[i].insert(prev_idx);
                        supports[prev_idx].insert(i);
                    }
                    height_map[y][x] = (new_top_h, Some(i));
                }
            }
        }

        let mut can_disintegrate_count = 0;
        for support in supports.iter().take(bricks.len()) {
            if support
                .iter()
                .all(|&supported_idx| supported_by[supported_idx].len() > 1)
            {
                can_disintegrate_count += 1;
            }
        }

        let mut fallen_sum = 0;
        for i in 0..bricks.len() {
            let mut q = VecDeque::new();
            q.push_back(i);

            let mut removed_supports = vec![0; bricks.len()];
            let mut fallen_count = 0;

            while let Some(curr) = q.pop_front() {
                for &next in &supports[curr] {
                    removed_supports[next] += 1;
                    if removed_supports[next] == supported_by[next].len() {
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
