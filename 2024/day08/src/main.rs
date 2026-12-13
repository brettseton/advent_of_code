use std::collections::{HashMap, HashSet};

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

#[derive(Debug, Hash, Eq, PartialEq, Clone)]
struct Point {
    x: i32,
    y: i32,
}

impl Point {
    fn new(x: i32, y: i32) -> Self {
        Point { x, y }
    }
}

#[derive(Debug)]
struct Grid {
    antennas: HashMap<char, Vec<Point>>,
    width: i32,
    height: i32,
}

impl Grid {
    fn parse(input: &str) -> Self {
        let cells: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
        let height = i32::try_from(cells.len()).expect("value fits in i32");
        let width = i32::try_from(cells[0].len()).expect("value fits in i32");
        let mut antennas: HashMap<char, Vec<Point>> = HashMap::new();

        for (y, row) in cells.iter().enumerate() {
            for (x, &ch) in row.iter().enumerate() {
                if ch != '.' {
                    antennas.entry(ch).or_default().push(Point::new(
                        i32::try_from(x).expect("value fits in i32"),
                        i32::try_from(y).expect("value fits in i32"),
                    ));
                }
            }
        }

        Grid {
            antennas,
            width,
            height,
        }
    }

    fn calculate_antinodes(&self, num_steps: i32) -> HashSet<Point> {
        let mut antinodes = HashSet::new();

        for positions in self.antennas.values() {
            for i in 0..positions.len() - 1 {
                for j in (i + 1)..positions.len() {
                    let a1 = &positions[i];
                    let a2 = &positions[j];

                    let dx = a2.x - a1.x;
                    let dy = a2.y - a1.y;

                    if dx >= 0 && dy >= 0 {
                        let points1 = self.generate_points_in_direction(a1, -dx, -dy, num_steps);
                        antinodes.extend(points1);

                        let points2 = self.generate_points_in_direction(a2, dx, dy, num_steps);
                        antinodes.extend(points2);
                    } else if dx >= 0 && dy < 0 {
                        panic!("dx >= 0 && dy < 0");
                    } else if dx < 0 && dy >= 0 {
                        let points1 = self.generate_points_in_direction(a1, -dx, -dy, num_steps);
                        antinodes.extend(points1);

                        let points2 = self.generate_points_in_direction(a2, dx, dy, num_steps);
                        antinodes.extend(points2);
                    } else if dx < 0 && dy < 0 {
                        panic!("dx >= 0 && dy < 0");
                    }
                }
            }
        }

        antinodes
    }

    fn generate_points_in_direction(
        &self,
        start: &Point,
        dx: i32,
        dy: i32,
        num_steps: i32,
    ) -> Vec<Point> {
        let mut points = Vec::new();
        let mut step = 1;

        while start.x + dx * step >= 0
            && start.x + dx * step < self.width
            && start.y + dy * step >= 0
            && start.y + dy * step < self.height
            && step <= num_steps
        {
            points.push(Point::new(start.x + dx * step, start.y + dy * step));
            step += 1;
        }

        points
    }

    fn count_antinodes(&self, num_steps: i32) -> usize {
        self.calculate_antinodes(num_steps).len()
    }

    fn count_antinodes_and_antennas(&self, num_steps: i32) -> usize {
        let antinodes = self.calculate_antinodes(num_steps);

        let antennas: HashSet<Point> = self
            .antennas
            .values()
            .flat_map(|v| v.iter().cloned())
            .collect();

        antinodes.len() + antennas.difference(&antinodes).count()
    }
}

fn part1(input: &str) -> usize {
    Grid::parse(input).count_antinodes(1)
}

fn part2(input: &str) -> usize {
    Grid::parse(input).count_antinodes_and_antennas(100)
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
        assert_eq!(part1(TEST_INPUT_1), 14);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 313);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 34);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 1064);
    }
}
