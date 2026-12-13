use std::collections::{HashMap, VecDeque};

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const CRYSTAL: u8 = b'#';
const ROBOT: u8 = b'@';
const SHELTER: u8 = b'S';

const UNREACHABLE: u16 = u16::MAX;
const DIRECTIONS: usize = 4;
/// Larger pair tables cost more to build than the search time they save.
const PAIR_TABLE_LIMIT: usize = 1 << 18;
const DENSE_STATE_LIMIT: u64 = 1 << 22;

#[derive(Clone, Copy, PartialEq)]
struct Cell(u16);

impl Cell {
    fn new(index: usize) -> Self {
        Self(u16::try_from(index).expect("compartment fits in u16"))
    }

    fn index(self) -> usize {
        usize::from(self.0)
    }
}

struct Compartment {
    exits: Vec<[Cell; DIRECTIONS]>,
    to_shelter: Vec<u16>,
    shelter: Cell,
}

impl Compartment {
    const START: Cell = Cell(0);

    fn explore(tiles: &[u8], stride: usize, robot: usize) -> Self {
        let mut local = HashMap::from([(robot, Self::START)]);
        let mut cells = vec![robot];
        let mut exits = Vec::new();
        let mut shelters = Vec::new();
        while let Some(&tile) = cells.get(exits.len()) {
            let here = Cell::new(exits.len());
            match tiles[tile] {
                ROBOT if tile != robot => panic!("the robot at {robot} shares its compartment"),
                SHELTER => shelters.push(here),
                _ => {}
            }
            exits.push(
                [tile - stride, tile + stride, tile - 1, tile + 1].map(|next| {
                    if tiles[next] == CRYSTAL {
                        return here;
                    }
                    *local.entry(next).or_insert_with(|| {
                        cells.push(next);
                        Cell::new(cells.len() - 1)
                    })
                }),
            );
        }
        let [shelter] = shelters[..] else {
            panic!("the robot at {robot} does not have exactly one shelter");
        };
        let mut to_shelter = vec![UNREACHABLE; exits.len()];
        to_shelter[shelter.index()] = 0;
        let mut queue = VecDeque::from([shelter]);
        while let Some(cell) = queue.pop_front() {
            for next in exits[cell.index()] {
                if to_shelter[next.index()] == UNREACHABLE {
                    to_shelter[next.index()] = to_shelter[cell.index()] + 1;
                    queue.push_back(next);
                }
            }
        }
        Self {
            exits,
            to_shelter,
            shelter,
        }
    }

    fn size(&self) -> usize {
        self.exits.len()
    }

    fn entrances(&self) -> [Vec<Vec<Cell>>; DIRECTIONS] {
        std::array::from_fn(|direction| {
            let mut entrances = vec![Vec::new(); self.size()];
            for (cell, exits) in (0..).map(Cell).zip(&self.exits) {
                entrances[exits[direction].index()].push(cell);
            }
            entrances
        })
    }
}

struct PairDistances {
    first: usize,
    second: usize,
    width: usize,
    steps: Vec<u16>,
}

impl PairDistances {
    fn between(compartments: &[Compartment], first: usize, second: usize) -> Self {
        let (a, b) = (&compartments[first], &compartments[second]);
        let width = b.size();
        let (into_a, into_b) = (a.entrances(), b.entrances());
        let mut steps = vec![UNREACHABLE; a.size() * width];
        steps[a.shelter.index() * width + b.shelter.index()] = 0;
        let mut queue = VecDeque::from([(a.shelter.index(), b.shelter.index())]);
        while let Some((x, y)) = queue.pop_front() {
            let next = steps[x * width + y] + 1;
            for (entrances_a, entrances_b) in into_a.iter().zip(&into_b) {
                for &from_x in &entrances_a[x] {
                    for &from_y in &entrances_b[y] {
                        let (x, y) = (from_x.index(), from_y.index());
                        let state = x * width + y;
                        if steps[state] == UNREACHABLE {
                            steps[state] = next;
                            queue.push_back((x, y));
                        }
                    }
                }
            }
        }
        Self {
            first,
            second,
            width,
            steps,
        }
    }

    fn lower_bound(&self, robots: &[Cell]) -> u16 {
        self.steps[robots[self.first].index() * self.width + robots[self.second].index()]
    }
}

enum Steps {
    Dense(Vec<u16>),
    Sparse(HashMap<u64, u16>),
}

impl Steps {
    fn new(states: u64) -> Self {
        if states <= DENSE_STATE_LIMIT {
            Self::Dense(vec![UNREACHABLE; states as usize])
        } else {
            Self::Sparse(HashMap::new())
        }
    }

    fn get(&self, state: u64) -> u16 {
        match self {
            Self::Dense(steps) => steps[state as usize],
            Self::Sparse(steps) => steps.get(&state).copied().unwrap_or(UNREACHABLE),
        }
    }

    fn improve(&mut self, state: u64, sent: u16) -> bool {
        if sent >= self.get(state) {
            return false;
        }
        match self {
            Self::Dense(steps) => steps[state as usize] = sent,
            Self::Sparse(steps) => {
                steps.insert(state, sent);
            }
        }
        true
    }
}

#[derive(Default)]
struct Frontier {
    buckets: Vec<Vec<(u64, u16)>>,
    lowest: usize,
}

impl Frontier {
    fn push(&mut self, estimate: usize, state: u64, sent: u16) {
        if self.buckets.len() <= estimate {
            self.buckets.resize_with(estimate + 1, Vec::new);
        }
        self.buckets[estimate].push((state, sent));
    }

    fn pop(&mut self) -> Option<(u64, u16)> {
        while self.lowest < self.buckets.len() {
            if let Some(entry) = self.buckets[self.lowest].pop() {
                return Some(entry);
            }
            self.lowest += 1;
        }
        None
    }
}

struct Region {
    compartments: Vec<Compartment>,
}

impl Region {
    fn parse_all(input: &str) -> impl Iterator<Item = Self> + '_ {
        input
            .split("\n\n")
            .map(|region| Self::parse(region.trim_end_matches('\n')))
    }

    fn parse(text: &str) -> Self {
        let rows: Vec<&str> = text.lines().collect();
        let width = rows.first().map_or(0, |row| row.len());
        let walled = |row: &str| row.bytes().all(|tile| tile == CRYSTAL);
        assert!(
            rows.iter().all(|row| {
                row.len() == width
                    && row.starts_with('#')
                    && row.ends_with('#')
                    && row.bytes().all(|tile| b"#.@S".contains(&tile))
            }) && rows.first().is_some_and(|row| walled(row))
                && rows.last().is_some_and(|row| walled(row)),
            "a region must be a rectangle of known tiles walled in by crystal"
        );
        let tiles = text.as_bytes();
        let compartments = (0..tiles.len())
            .filter(|&tile| tiles[tile] == ROBOT)
            .map(|robot| Compartment::explore(tiles, width + 1, robot))
            .collect();
        Self { compartments }
    }

    fn separate_instructions(&self) -> usize {
        self.compartments
            .iter()
            .map(|compartment| usize::from(compartment.to_shelter[Compartment::START.index()]))
            .sum()
    }

    fn pack(&self, robots: &[Cell]) -> u64 {
        robots
            .iter()
            .zip(&self.compartments)
            .rev()
            .fold(0, |state, (&cell, compartment)| {
                state * compartment.size() as u64 + u64::from(cell.0)
            })
    }

    fn unpack(&self, mut state: u64, robots: &mut Vec<Cell>) {
        robots.clear();
        for compartment in &self.compartments {
            robots.push(Cell((state % compartment.size() as u64) as u16));
            state /= compartment.size() as u64;
        }
    }

    fn broadcast_instructions(&self) -> usize {
        let count = self.compartments.len();
        let pairs: Vec<PairDistances> = (0..count)
            .flat_map(|first| (first + 1..count).map(move |second| (first, second)))
            .filter(|&(first, second)| {
                self.compartments[first].size() * self.compartments[second].size()
                    <= PAIR_TABLE_LIMIT
            })
            .map(|(first, second)| PairDistances::between(&self.compartments, first, second))
            .collect();
        let lower_bound = |robots: &[Cell]| {
            let alone = robots
                .iter()
                .zip(&self.compartments)
                .map(|(&cell, compartment)| compartment.to_shelter[cell.index()]);
            let paired = pairs.iter().map(|pair| pair.lower_bound(robots));
            alone.chain(paired).max().unwrap_or(0)
        };
        let states = self.compartments.iter().map(|c| c.size() as u64).product();
        let mut best = Steps::new(states);
        let mut frontier = Frontier::default();
        let start = vec![Compartment::START; count];
        let start_state = self.pack(&start);
        best.improve(start_state, 0);
        frontier.push(lower_bound(&start) as usize, start_state, 0);
        let (mut robots, mut moved) = (Vec::new(), Vec::new());
        while let Some((state, sent)) = frontier.pop() {
            if best.get(state) < sent {
                continue;
            }
            self.unpack(state, &mut robots);
            if lower_bound(&robots) == 0 {
                return sent as usize;
            }
            for direction in 0..DIRECTIONS {
                moved.clear();
                moved.extend(
                    robots
                        .iter()
                        .zip(&self.compartments)
                        .map(|(&cell, compartment)| compartment.exits[cell.index()][direction]),
                );
                let remaining = lower_bound(&moved);
                let next = self.pack(&moved);
                if remaining != UNREACHABLE && best.improve(next, sent + 1) {
                    frontier.push((sent + 1 + remaining) as usize, next, sent + 1);
                }
            }
        }
        panic!("the robots can never all be sheltered at once")
    }
}

fn part1(input: &str) -> u64 {
    Region::parse_all(input)
        .map(|region| region.separate_instructions() as u64)
        .product()
}

fn part2(input: &str) -> u64 {
    Region::parse_all(input)
        .map(|region| region.broadcast_instructions() as u64)
        .product()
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
        assert_eq!(part1(TEST_INPUT_1), 48384);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 33525596160);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 11424);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 620928000);
    }
}
