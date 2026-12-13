use std::collections::VecDeque;

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");
const TEST_INPUT_3: &str = include_str!("../input/test3.txt");
const TEST_INPUT_4: &str = include_str!("../input/test4.txt");
const TEST_INPUT_5: &str = include_str!("../input/test5.txt");

struct PipeMap {
    start_location: Point,
    map: Vec<char>,
    map_width: usize,
    map_height: usize,
}

impl PipeMap {
    fn parse(input: &str) -> Self {
        let map_width = input.lines().nth(0).unwrap_or("").len();
        let map_height = input.lines().count();
        let map: Vec<char> = input.lines().flat_map(|x| x.chars()).collect();
        let start_location = map
            .iter()
            .enumerate()
            .position(|(_y, ch)| *ch == 'S')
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

    fn get(&self, x: usize, y: usize) -> Option<char> {
        if x < self.map_width && y < self.map_height {
            let index = self.get_1d(x, y);
            Some(self.map[index])
        } else {
            None
        }
    }

    fn get_1d(&self, x: usize, y: usize) -> usize {
        x + y * self.map_width
    }

    fn get_1d_from_point(&self, p: &Point) -> usize {
        self.get_1d(p.x, p.y)
    }

    fn get_loop_length(&self) -> usize {
        *self
            .get_loop()
            .iter()
            .flat_map(|x| x.iter())
            .max()
            .expect("needs an element") as usize
    }

    fn get_loop_area(&self) -> i32 {
        let mut visited_map = vec![-1; self.map_height * self.map_width];
        visited_map[self.start_location.x + self.start_location.y * self.map_width] = 0;

        let mut search_queue = VecDeque::new();

        let connected_neighbors = self.get_start_neighbors(&self.start_location);

        search_queue.push_back((
            connected_neighbors.first().unwrap().clone(),
            self.start_location.clone(),
        ));

        let mut area: i32 = 0;

        while let Some(point) = search_queue.pop_front() {
            if visited_map[self.get_1d_from_point(&point.0)] != -1 {
                continue;
            }

            // Shoelace formula https://en.wikipedia.org/wiki/Shoelace_formula
            area += (point.1.y as i32 + point.0.y as i32) * (point.1.x as i32 - point.0.x as i32);

            visited_map[self.get_1d_from_point(&point.0)] =
                visited_map[self.get_1d_from_point(&point.1)] + 1;
            let neighbors = self.get_connected_neighbors(&point.0);

            for neighbor in neighbors {
                if visited_map[self.get_1d_from_point(&neighbor)] != -1 {
                    continue;
                }
                search_queue.push_back((
                    neighbor,
                    Point {
                        x: point.0.x,
                        y: point.0.y,
                    },
                ));
            }
        }

        // Pick's theorem https://en.wikipedia.org/wiki/Pick%27s_theorem
        let loop_length = visited_map.iter().max().unwrap() + 1;
        area.abs() / 2 + 1 - loop_length / 2
    }

    fn get_loop(&self) -> Vec<Vec<i32>> {
        let mut visited_map = vec![-1; self.map_height * self.map_width];
        visited_map[self.start_location.x + self.start_location.y * self.map_width] = 0;

        let mut search_queue = VecDeque::new();

        let connected_neighbors = self.get_start_neighbors(&self.start_location);

        for neighbor in connected_neighbors {
            search_queue.push_back((neighbor, self.start_location.clone()));
        }

        while let Some(point) = search_queue.pop_front() {
            if visited_map[self.get_1d_from_point(&point.0)] != -1 {
                continue;
            }
            visited_map[self.get_1d_from_point(&point.0)] =
                visited_map[self.get_1d_from_point(&point.1)] + 1;
            let neighbors = self.get_connected_neighbors(&point.0);

            for neighbor in neighbors {
                search_queue.push_back((
                    neighbor,
                    Point {
                        x: point.0.x,
                        y: point.0.y,
                    },
                ));
            }
        }

        visited_map
            .chunks(self.map_width)
            .map(|x| x.to_vec())
            .collect::<Vec<Vec<i32>>>()
    }

    fn get_start_neighbors(&self, start: &Point) -> Vec<Point> {
        let mut start_neighbors = Vec::new();

        if start.x > 0
            && Self::get_connection_directions(self.get(start.x - 1, start.y).unwrap_or('.'))
                .contains(&Directions::East)
        {
            start_neighbors.push(Point {
                x: start.x - 1,
                y: start.y,
            });
        }
        if start.x < self.map_width - 1
            && Self::get_connection_directions(self.get(start.x + 1, start.y).unwrap_or('.'))
                .contains(&Directions::West)
        {
            start_neighbors.push(Point {
                x: start.x + 1,
                y: start.y,
            });
        }

        if start.y > 0
            && Self::get_connection_directions(self.get(start.x, start.y - 1).unwrap_or('.'))
                .contains(&Directions::South)
        {
            start_neighbors.push(Point {
                x: start.x,
                y: start.y - 1,
            });
        }

        if start.y < self.map_height - 1
            && Self::get_connection_directions(self.get(start.x, start.y + 1).unwrap_or('.'))
                .contains(&Directions::North)
        {
            start_neighbors.push(Point {
                x: start.x,
                y: start.y + 1,
            });
        }

        start_neighbors
    }

    fn get_connection_directions(pipe: char) -> Vec<Directions> {
        match pipe {
            'S' => vec![
                Directions::North,
                Directions::East,
                Directions::South,
                Directions::West,
            ],
            '|' => vec![Directions::North, Directions::South],
            '-' => vec![Directions::East, Directions::West],
            'L' => vec![Directions::North, Directions::East],
            'J' => vec![Directions::North, Directions::West],
            '7' => vec![Directions::South, Directions::West],
            'F' => vec![Directions::East, Directions::South],
            '.' => vec![],
            _ => panic!("unexpected character"),
        }
    }

    fn get_connected_neighbors(&self, p: &Point) -> Vec<Point> {
        let pipe1_connections = Self::get_connection_directions(self.get(p.x, p.y).unwrap_or('.'));
        self.get_neighbors_from_directions(p, pipe1_connections)
    }

    fn get_neighbors_from_directions(&self, p: &Point, directions: Vec<Directions>) -> Vec<Point> {
        let mut neighbors = Vec::new();
        for direction in directions {
            match direction {
                Directions::North => neighbors.push(Point { x: p.x, y: p.y - 1 }),
                Directions::East => neighbors.push(Point { x: p.x + 1, y: p.y }),
                Directions::South => neighbors.push(Point { x: p.x, y: p.y + 1 }),
                Directions::West => neighbors.push(Point { x: p.x - 1, y: p.y }),
            }
        }
        neighbors
    }
}

#[derive(Clone)]
struct Point {
    x: usize,
    y: usize,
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
