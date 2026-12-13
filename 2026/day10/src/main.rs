use std::collections::HashMap;

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const CRYSTAL: u8 = b'#';
const ROBOT: u8 = b'@';
const SHELTER: u8 = b'S';

const UNREACHABLE: u16 = u16::MAX;
const DIRECTIONS: usize = 4;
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
    climbs: Vec<Climb>,
    to_shelter: Vec<u16>,
    start: Cell,
}

#[derive(Clone, Copy)]
struct Climb {
    parent: Cell,
    direction: usize,
}

impl Compartment {
    const SHELTER: Cell = Cell(0);

    fn explore(tiles: &[u8], stride: usize, robot: usize) -> Self {
        let mut local = vec![None; tiles.len()];
        local[robot] = Some(Cell(0));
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
                    *local[next].get_or_insert_with(|| {
                        cells.push(next);
                        Cell::new(cells.len() - 1)
                    })
                }),
            );
        }
        let [shelter] = shelters[..] else {
            panic!("the robot at {robot} does not have exactly one shelter");
        };
        let passages: usize = (0..)
            .map(Cell)
            .zip(&exits)
            .map(|(cell, exits)| exits.iter().filter(|&&exit| exit != cell).count())
            .sum();
        assert_eq!(
            passages,
            2 * (exits.len() - 1),
            "the robot at {robot} is not in a tree maze"
        );
        Self::from_shelter(&exits, shelter)
    }

    fn from_shelter(found: &[[Cell; DIRECTIONS]], shelter: Cell) -> Self {
        let mut renamed = vec![None; found.len()];
        renamed[shelter.index()] = Some(Self::SHELTER);
        let mut order = vec![shelter];
        let mut climbs = vec![Climb {
            parent: Self::SHELTER,
            direction: DIRECTIONS,
        }];
        let mut to_shelter = vec![0];
        let mut head = 0;
        while let Some(&cell) = order.get(head) {
            for (direction, next) in found[cell.index()].into_iter().enumerate() {
                if renamed[next.index()].is_none() {
                    renamed[next.index()] = Some(Cell::new(order.len()));
                    order.push(next);
                    climbs.push(Climb {
                        parent: Cell::new(head),
                        direction: direction ^ 1,
                    });
                    to_shelter.push(to_shelter[head] + 1);
                }
            }
            head += 1;
        }
        let rename = |cell: Cell| renamed[cell.index()].expect("every cell reaches the shelter");
        Self {
            exits: order
                .iter()
                .map(|cell| found[cell.index()].map(rename))
                .collect(),
            climbs,
            to_shelter,
            start: rename(Cell(0)),
        }
    }

    fn size(&self) -> usize {
        self.exits.len()
    }
}

struct PairBound {
    first: usize,
    second: usize,
    width: usize,
    steps: Vec<u16>,
}

impl PairBound {
    fn between(compartments: &[Compartment], first: usize, second: usize) -> Self {
        let (a, b) = (&compartments[first], &compartments[second]);
        let width = b.size();
        let mut steps = vec![0; a.size() * width];
        steps[..width].copy_from_slice(&b.to_shelter);
        for (row, climb) in a.climbs.iter().enumerate().skip(1) {
            let (done, rest) = steps.split_at_mut(row * width);
            let above = &done[climb.parent.index() * width..][..width];
            let here = &mut rest[..width];
            here[0] = a.to_shelter[row];
            for (column, other) in b.climbs.iter().enumerate().skip(1) {
                let parent = other.parent.index();
                let via = if other.direction == climb.direction {
                    above[parent]
                } else {
                    above[column].min(here[parent])
                };
                here[column] = via + 1;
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
            Self::Dense(vec![UNREACHABLE; Self::slot(states)])
        } else {
            Self::Sparse(HashMap::new())
        }
    }

    fn slot(state: u64) -> usize {
        usize::try_from(state).expect("dense states fit in memory, so they fit in usize")
    }

    fn get(&self, state: u64) -> u16 {
        match self {
            Self::Dense(steps) => steps[Self::slot(state)],
            Self::Sparse(steps) => steps.get(&state).copied().unwrap_or(UNREACHABLE),
        }
    }

    fn improve(&mut self, state: u64, sent: u16) -> bool {
        if sent >= self.get(state) {
            return false;
        }
        match self {
            Self::Dense(steps) => steps[Self::slot(state)] = sent,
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
    fn parse_all(input: &str) -> impl Iterator<Item = Self> {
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
            .map(|compartment| usize::from(compartment.to_shelter[compartment.start.index()]))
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

    #[expect(
        clippy::cast_possible_truncation,
        reason = "hot loop: the remainder is below compartment.size(), which fits in u16"
    )]
    fn unpack(&self, mut state: u64, robots: &mut Vec<Cell>) {
        robots.clear();
        for compartment in &self.compartments {
            robots.push(Cell((state % compartment.size() as u64) as u16));
            state /= compartment.size() as u64;
        }
    }

    fn broadcast_instructions(&self) -> usize {
        let count = self.compartments.len();
        let pairs: Vec<PairBound> = (0..count)
            .flat_map(|first| (first + 1..count).map(move |second| (first, second)))
            .map(|(first, second)| PairBound::between(&self.compartments, first, second))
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
        let start: Vec<Cell> = self.compartments.iter().map(|c| c.start).collect();
        let start_state = self.pack(&start);
        best.improve(start_state, 0);
        frontier.push(lower_bound(&start) as usize, start_state, 0);
        let (mut robots, mut moved) = (Vec::new(), Vec::new());
        while let Some((state, sent)) = frontier.pop() {
            if best.get(state) < sent {
                continue;
            }
            if state == 0 {
                return sent as usize;
            }
            self.unpack(state, &mut robots);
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
                if best.improve(next, sent + 1) {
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
        assert_eq!(part1(TEST_INPUT_2), 33_525_596_160);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 11424);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 620_928_000);
    }
}
