use std::{cmp::Reverse, collections::VecDeque};

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

#[derive(Clone, Copy, PartialEq)]
enum Slopes {
    Icy,
    Dry,
}

#[derive(Clone, Copy)]
enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    const ALL: [Direction; 4] = [
        Direction::North,
        Direction::East,
        Direction::South,
        Direction::West,
    ];

    fn slope(self) -> u8 {
        match self {
            Direction::North => b'^',
            Direction::East => b'>',
            Direction::South => b'v',
            Direction::West => b'<',
        }
    }
}

struct Trail {
    grid: Vec<u8>,
    width: usize,
    height: usize,
}

impl Trail {
    fn parse(input: &str) -> Trail {
        let width = input.lines().next().map_or(0, str::len);
        let grid: Vec<u8> = input.lines().flat_map(str::bytes).collect();
        let height = grid.len() / width;
        Trail {
            grid,
            width,
            height,
        }
    }

    fn step(&self, cell: usize, direction: Direction) -> Option<usize> {
        let (x, y) = (cell % self.width, cell / self.width);
        let next = match direction {
            Direction::North if y > 0 => cell - self.width,
            Direction::South if y + 1 < self.height => cell + self.width,
            Direction::West if x > 0 => cell - 1,
            Direction::East if x + 1 < self.width => cell + 1,
            Direction::North | Direction::East | Direction::South | Direction::West => return None,
        };
        (self.grid[next] != b'#').then_some(next)
    }

    fn is_junction(&self, cell: usize) -> bool {
        self.grid[cell] != b'#'
            && Direction::ALL
                .iter()
                .filter(|&&direction| self.step(cell, direction).is_some())
                .count()
                > 2
    }

    fn allows(&self, cell: usize, direction: Direction) -> bool {
        let tile = self.grid[cell];
        tile == b'.' || tile == direction.slope()
    }

    fn opening(&self, row: usize) -> usize {
        let offset = row * self.width;
        offset
            + self.grid[offset..offset + self.width]
                .iter()
                .position(|&tile| tile == b'.')
                .expect("row has an opening")
    }

    fn graph(&self) -> Graph {
        let mut cells = vec![self.opening(0), self.opening(self.height - 1)];
        cells.extend((0..self.grid.len()).filter(|&cell| self.is_junction(cell)));
        assert!(cells.len() <= 64, "too many junctions for a u64 mask");

        let mut node = vec![None; self.grid.len()];
        for (index, &cell) in cells.iter().enumerate() {
            node[cell] = Some(index);
        }

        let edges = cells
            .iter()
            .map(|&cell| {
                Direction::ALL
                    .iter()
                    .filter_map(|&direction| self.corridor(cell, direction, &node))
                    .collect()
            })
            .collect();
        Graph {
            edges,
            start: 0,
            end: 1,
        }
    }

    fn corridor(&self, from: usize, direction: Direction, node: &[Option<usize>]) -> Option<Edge> {
        let mut downhill = self.allows(from, direction);
        let mut previous = from;
        let mut current = self.step(from, direction)?;
        let mut len = 1;
        while node[current].is_none() {
            let (direction, next) = Direction::ALL.iter().find_map(|&direction| {
                self.step(current, direction)
                    .filter(|&next| next != previous)
                    .map(|next| (direction, next))
            })?;
            downhill &= self.allows(current, direction);
            previous = current;
            current = next;
            len += 1;
        }
        Some(Edge {
            to: node[current]?,
            len,
            downhill,
        })
    }
}

#[derive(Clone, Copy)]
struct Edge {
    to: usize,
    len: usize,
    downhill: bool,
}

struct Graph {
    edges: Vec<Vec<Edge>>,
    start: usize,
    end: usize,
}

impl Graph {
    fn longest_hike(&self, slopes: Slopes) -> usize {
        let mut routes: Vec<Vec<(usize, usize)>> = self
            .edges
            .iter()
            .map(|edges| {
                edges
                    .iter()
                    .filter(|edge| edge.downhill || slopes == Slopes::Dry)
                    .map(|edge| (edge.to, edge.len))
                    .collect()
            })
            .collect();

        if let [exit] = self.edges[self.end][..] {
            routes[exit.to].retain(|&(to, _)| to == self.end);
        }

        let rim = self.rim_distances();
        for (from, routes) in routes.iter_mut().enumerate() {
            if let Some(from_rim) = rim[from] {
                routes.retain(|&(to, _)| rim[to].is_none_or(|to_rim| to_rim > from_rim));
            }
        }

        Hike::new(routes, self.end).longest_from(self.start)
    }

    fn rim_distances(&self) -> Vec<Option<usize>> {
        let on_rim: Vec<bool> = self.edges.iter().map(|edges| edges.len() < 4).collect();
        let mut distance = vec![None; self.edges.len()];
        distance[self.start] = Some(0);
        let mut queue = VecDeque::from([self.start]);
        while let Some(node) = queue.pop_front() {
            let next_distance = distance[node].map(|d| d + 1);
            for edge in &self.edges[node] {
                if on_rim[edge.to] && distance[edge.to].is_none() {
                    distance[edge.to] = next_distance;
                    queue.push_back(edge.to);
                }
            }
        }
        distance
    }
}

struct Hike {
    routes: Vec<Vec<(usize, usize)>>,
    reach: Vec<usize>,
    end: usize,
    longest: usize,
}

impl Hike {
    fn new(mut routes: Vec<Vec<(usize, usize)>>, end: usize) -> Hike {
        for routes in &mut routes {
            routes.sort_unstable_by_key(|&(_, len)| Reverse(len));
        }
        let reach = routes
            .iter()
            .map(|routes| routes.first().map_or(0, |&(_, len)| len))
            .collect();
        Hike {
            routes,
            reach,
            end,
            longest: 0,
        }
    }

    fn longest_from(mut self, start: usize) -> usize {
        let potential = self.reach.iter().sum();
        self.walk(start, 1 << start, 0, potential);
        self.longest
    }

    fn walk(&mut self, node: usize, visited: u64, length: usize, potential: usize) {
        if node == self.end {
            self.longest = self.longest.max(length);
            return;
        }
        if length + potential <= self.longest {
            return;
        }
        let potential = potential - self.reach[node];
        for index in 0..self.routes[node].len() {
            let (next, len) = self.routes[node][index];
            if visited & (1 << next) == 0 {
                self.walk(next, visited | (1 << next), length + len, potential);
            }
        }
    }
}

fn part1(input: &str) -> usize {
    Trail::parse(input).graph().longest_hike(Slopes::Icy)
}

fn part2(input: &str) -> usize {
    Trail::parse(input).graph().longest_hike(Slopes::Dry)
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
        assert_eq!(part1(TEST_INPUT_1), 94);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 2246);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 154);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 6622);
    }
}
