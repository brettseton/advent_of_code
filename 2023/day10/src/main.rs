use std::collections::VecDeque;

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");
const TEST_INPUT_3: &str = include_str!("../input/test3.txt");
const TEST_INPUT_4: &str = include_str!("../input/test4.txt");
const TEST_INPUT_5: &str = include_str!("../input/test5.txt");

struct PipeMap {
    start_location: Point,
    map: Vec<u8>,
    map_width: usize,
    map_height: usize,
}

impl PipeMap {
    fn parse(input: &str) -> Self {
        let map_width = input.lines().nth(0).unwrap_or("").len();
        let map_height = input.lines().count();
        let mut map = Vec::with_capacity(map_width * map_height);
        map.extend(input.lines().flat_map(|x| x.bytes()));
        let start_location = map
            .iter()
            .position(|ch| *ch == b'S')
            .map(|pos| (pos % map_width, pos / map_width))
            .expect("needs to be a start location");

        Self {
            start_location: Point {
                x: start_location.0,
                y: start_location.1,
            },
            map,
            map_width,
            map_height,
        }
    }

    fn get(&self, x: usize, y: usize) -> Option<u8> {
        (x < self.map_width && y < self.map_height).then(|| {
            let index = self.get_1d(x, y);
            self.map[index]
        })
    }

    fn get_1d(&self, x: usize, y: usize) -> usize {
        x + y * self.map_width
    }

    fn get_1d_from_point(&self, p: &Point) -> usize {
        self.get_1d(p.x, p.y)
    }

    fn get_loop_length(&self) -> usize {
        usize::try_from(*self.get_loop().iter().max().expect("needs an element"))
            .expect("distances are non-negative")
    }

    fn get_loop_area(&self) -> i32 {
        let mut visited_map = vec![-1; self.map_height * self.map_width];
        visited_map[self.start_location.x + self.start_location.y * self.map_width] = 0;

        let mut search_queue = VecDeque::new();

        let first_neighbor = self
            .get_start_neighbors(&self.start_location)
            .next()
            .expect("the start tile has a connected neighbor");

        search_queue.push_back((first_neighbor, self.start_location.clone()));

        let mut area: i32 = 0;

        while let Some(point) = search_queue.pop_front() {
            if visited_map[self.get_1d_from_point(&point.0)] != -1 {
                continue;
            }

            // Shoelace formula https://en.wikipedia.org/wiki/Shoelace_formula
            let (previous_x, previous_y) = point.1.signed();
            let (current_x, current_y) = point.0.signed();
            area += (previous_y + current_y) * (previous_x - current_x);

            visited_map[self.get_1d_from_point(&point.0)] =
                visited_map[self.get_1d_from_point(&point.1)] + 1;

            for neighbor in self.get_connected_neighbors(&point.0) {
                if visited_map[self.get_1d_from_point(&neighbor)] != -1 {
                    continue;
                }
                search_queue.push_back((neighbor, point.0.clone()));
            }
        }

        // Pick's theorem https://en.wikipedia.org/wiki/Pick%27s_theorem
        let loop_length = visited_map.iter().max().expect("the grid is not empty") + 1;
        area.abs() / 2 + 1 - loop_length / 2
    }

    fn get_loop(&self) -> Vec<i32> {
        let mut visited_map = vec![-1; self.map_height * self.map_width];
        visited_map[self.start_location.x + self.start_location.y * self.map_width] = 0;

        let mut search_queue = VecDeque::new();

        for neighbor in self.get_start_neighbors(&self.start_location) {
            search_queue.push_back((neighbor, self.start_location.clone()));
        }

        while let Some(point) = search_queue.pop_front() {
            if visited_map[self.get_1d_from_point(&point.0)] != -1 {
                continue;
            }
            visited_map[self.get_1d_from_point(&point.0)] =
                visited_map[self.get_1d_from_point(&point.1)] + 1;

            for neighbor in self.get_connected_neighbors(&point.0) {
                search_queue.push_back((neighbor, point.0.clone()));
            }
        }

        visited_map
    }

    fn get_start_neighbors(&self, start: &Point) -> impl Iterator<Item = Point> {
        let west = (start.x > 0
            && Self::get_connection_directions(self.get(start.x - 1, start.y).unwrap_or(b'.'))
                .contains(&Directions::East))
        .then(|| Point {
            x: start.x - 1,
            y: start.y,
        });
        let east = (start.x < self.map_width - 1
            && Self::get_connection_directions(self.get(start.x + 1, start.y).unwrap_or(b'.'))
                .contains(&Directions::West))
        .then(|| Point {
            x: start.x + 1,
            y: start.y,
        });
        let north = (start.y > 0
            && Self::get_connection_directions(self.get(start.x, start.y - 1).unwrap_or(b'.'))
                .contains(&Directions::South))
        .then(|| Point {
            x: start.x,
            y: start.y - 1,
        });
        let south = (start.y < self.map_height - 1
            && Self::get_connection_directions(self.get(start.x, start.y + 1).unwrap_or(b'.'))
                .contains(&Directions::North))
        .then(|| Point {
            x: start.x,
            y: start.y + 1,
        });

        [west, east, north, south].into_iter().flatten()
    }

    fn get_connection_directions(pipe: u8) -> &'static [Directions] {
        match pipe {
            b'S' => &[
                Directions::North,
                Directions::East,
                Directions::South,
                Directions::West,
            ],
            b'|' => &[Directions::North, Directions::South],
            b'-' => &[Directions::East, Directions::West],
            b'L' => &[Directions::North, Directions::East],
            b'J' => &[Directions::North, Directions::West],
            b'7' => &[Directions::South, Directions::West],
            b'F' => &[Directions::East, Directions::South],
            b'.' => &[],
            _ => panic!("unexpected character"),
        }
    }

    fn get_connected_neighbors(&self, p: &Point) -> impl Iterator<Item = Point> {
        Self::get_connection_directions(self.get(p.x, p.y).unwrap_or(b'.'))
            .iter()
            .map(|direction| match direction {
                Directions::North => Point { x: p.x, y: p.y - 1 },
                Directions::East => Point { x: p.x + 1, y: p.y },
                Directions::South => Point { x: p.x, y: p.y + 1 },
                Directions::West => Point { x: p.x - 1, y: p.y },
            })
    }
}

#[derive(Clone)]
struct Point {
    x: usize,
    y: usize,
}

impl Point {
    fn signed(&self) -> (i32, i32) {
        (
            i32::try_from(self.x).expect("coordinate fits in i32"),
            i32::try_from(self.y).expect("coordinate fits in i32"),
        )
    }
}

#[derive(PartialEq)]
enum Directions {
    North,
    East,
    South,
    West,
}

fn part1(input: &str) -> usize {
    PipeMap::parse(input).get_loop_length()
}

fn part2(input: &str) -> i32 {
    PipeMap::parse(input).get_loop_area()
}

fn main() {
    println!("Part 1 test 1: {}", part1(TEST_INPUT_1));
    println!("Part 1 test 2: {}", part1(TEST_INPUT_2));

    println!("Part 2 test 1: {}", part2(TEST_INPUT_1));
    println!("Part 2 test 2: {}", part2(TEST_INPUT_2));
    println!("Part 2 test 3: {}", part2(TEST_INPUT_3));
    println!("Part 2 test 4: {}", part2(TEST_INPUT_4));
    println!("Part 2 test 5: {}", part2(TEST_INPUT_5));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1_part1() {
        assert_eq!(part1(TEST_INPUT_1), 8);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 6927);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 1);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 467);
    }

    #[test]
    fn test3_part2() {
        assert_eq!(part2(TEST_INPUT_3), 4);
    }

    #[test]
    fn test4_part2() {
        assert_eq!(part2(TEST_INPUT_4), 8);
    }

    #[test]
    fn test5_part2() {
        assert_eq!(part2(TEST_INPUT_5), 10);
    }
}
