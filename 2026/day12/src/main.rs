use std::collections::VecDeque;
use std::ops::Index;

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const WORKSHOP_ROOM: u8 = b'T';
const EXPANSIONS: usize = 8;
const UNREACHABLE: u64 = u64::MAX;

#[derive(Clone, Copy, PartialEq)]
enum Side {
    North,
    East,
    South,
    West,
}

impl Side {
    const ALL: [Self; 4] = [Self::North, Self::East, Self::South, Self::West];

    fn opposite(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::East => Self::West,
            Self::South => Self::North,
            Self::West => Self::East,
        }
    }

    fn step(self) -> (isize, isize) {
        match self {
            Self::North => (-1, 0),
            Self::East => (0, 1),
            Self::South => (1, 0),
            Self::West => (0, -1),
        }
    }
}

#[derive(Clone, Copy)]
struct Grid {
    size: usize,
}

impl Grid {
    fn edge(self, side: Side, offset: usize) -> usize {
        let last = self.size - 1;
        let (row, column) = match side {
            Side::North => (0, offset),
            Side::East => (offset, last),
            Side::South => (last, offset),
            Side::West => (offset, 0),
        };
        row * self.size + column
    }

    fn middle(self, side: Side) -> usize {
        self.edge(side, self.size / 2)
    }

    fn neighbour(self, position: usize, side: Side) -> Option<usize> {
        let (row_step, column_step) = side.step();
        let row = (position / self.size).checked_add_signed(row_step)?;
        let column = (position % self.size).checked_add_signed(column_step)?;
        (row < self.size && column < self.size).then_some(row * self.size + column)
    }
}

#[derive(Clone, Copy)]
struct Crossings([[u64; 4]; 4]);

impl Crossings {
    fn between(&self, from: Side, to: Side) -> u64 {
        self.0[from as usize][to as usize]
    }

    fn connects(&self, from: Side, to: Side) -> bool {
        self.between(from, to) != UNREACHABLE
    }

    fn connections(&self) -> [[bool; 4]; 4] {
        self.0.map(|row| row.map(|steps| steps != UNREACHABLE))
    }
}

#[derive(Clone, Copy)]
struct RoomId(usize);

impl Index<RoomId> for [Crossings] {
    type Output = Crossings;

    fn index(&self, index: RoomId) -> &Crossings {
        &self[index.0]
    }
}

struct Leg {
    room: RoomId,
    from: Side,
    to: Side,
}

struct Route(Vec<Leg>);

impl Route {
    fn steps(&self, below: &[Crossings]) -> u64 {
        let between_blocks = self.0.len() as u64 - 1;
        let across_blocks: u64 = self
            .0
            .iter()
            .map(|leg| below[leg.room].between(leg.from, leg.to))
            .sum();
        between_blocks + across_blocks
    }
}

struct Routes([[Option<Route>; 4]; 4]);

impl Routes {
    fn crossings(&self, below: &[Crossings]) -> Crossings {
        Crossings(self.0.each_ref().map(|row| {
            row.each_ref().map(|route| {
                route
                    .as_ref()
                    .map_or(UNREACHABLE, |route| route.steps(below))
            })
        }))
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Door(usize);

impl Door {
    fn new(block: usize, side: Side) -> Self {
        Self(block * 4 + side as usize)
    }

    fn block(self) -> usize {
        self.0 / 4
    }

    fn side(self) -> Side {
        Side::ALL[self.0 % 4]
    }
}

struct Plan<'a> {
    grid: Grid,
    blocks: &'a [RoomId],
    below: &'a [Crossings],
}

impl Plan<'_> {
    fn connects(&self, block: usize, from: Side, to: Side) -> bool {
        self.below[self.blocks[block]].connects(from, to)
    }

    fn explore(&self, start: Door) -> Vec<Option<Door>> {
        let mut came_from = vec![None; self.blocks.len() * 4];
        came_from[start.0] = Some(start);
        let mut pending = vec![start];
        while let Some(door) = pending.pop() {
            let (block, entered) = (door.block(), door.side());
            for exit in Side::ALL {
                if exit == entered || !self.connects(block, entered, exit) {
                    continue;
                }
                let Some(next_block) = self.grid.neighbour(block, exit) else {
                    continue;
                };
                let next = Door::new(next_block, exit.opposite());
                assert!(
                    came_from[next.0].is_none(),
                    "the blocks must form a maze without loops"
                );
                came_from[next.0] = Some(door);
                pending.push(next);
            }
        }
        came_from
    }

    fn route(&self, came_from: &[Option<Door>], to: Side) -> Option<Route> {
        let block = self.grid.middle(to);
        let entered = Side::ALL.into_iter().find(|&side| {
            came_from[Door::new(block, side).0].is_some() && self.connects(block, side, to)
        })?;
        let mut legs = vec![Leg {
            room: self.blocks[block],
            from: entered,
            to,
        }];
        let mut door = Door::new(block, entered);
        while let Some(previous) = came_from[door.0].filter(|&previous| previous != door) {
            legs.push(Leg {
                room: self.blocks[previous.block()],
                from: previous.side(),
                to: door.side().opposite(),
            });
            door = previous;
        }
        Some(Route(legs))
    }

    fn routes(&self) -> Routes {
        self.assert_only_middle_doors_lead_out();
        Routes(Side::ALL.map(|from| {
            let came_from = self.explore(Door::new(self.grid.middle(from), from));
            Side::ALL.map(|to| self.route(&came_from, to))
        }))
    }

    fn linked_doors(&self, door: Door) -> impl Iterator<Item = Door> {
        let (block, side) = (door.block(), door.side());
        let inside = Side::ALL
            .into_iter()
            .filter(move |&other| other != side && self.connects(block, side, other))
            .map(move |other| Door::new(block, other));
        let outside = self
            .grid
            .neighbour(block, side)
            .map(|next| Door::new(next, side.opposite()));
        inside.chain(outside)
    }

    fn assert_only_middle_doors_lead_out(&self) {
        let size = self.grid.size;
        let edge_doors = Side::ALL.into_iter().flat_map(|side| {
            (0..size).map(move |offset| (offset, Door::new(self.grid.edge(side, offset), side)))
        });
        let mut group: Vec<Option<Door>> = vec![None; self.blocks.len() * 4];
        for (_, start) in edge_doors.clone() {
            if group[start.0].is_some() {
                continue;
            }
            group[start.0] = Some(start);
            let mut pending = vec![start];
            while let Some(door) = pending.pop() {
                for next in self.linked_doors(door) {
                    if group[next.0].is_none() {
                        group[next.0] = Some(start);
                        pending.push(next);
                    }
                }
            }
        }
        let leader = |door: Door| {
            group[door.0]
                .expect("every edge door starts or joins a group")
                .0
        };
        let mut edge_doors_in_group = vec![0; group.len()];
        for (_, door) in edge_doors.clone() {
            edge_doors_in_group[leader(door)] += 1;
        }
        for (offset, door) in edge_doors {
            assert!(
                offset == size / 2 || edge_doors_in_group[leader(door)] == 1,
                "an edge door off the middle leads to another edge door"
            );
        }
    }
}

struct Room {
    recursive: Vec<RoomId>,
    floor: Vec<bool>,
}

impl Room {
    fn steps_from(&self, grid: Grid, start: usize) -> Vec<u64> {
        let mut steps = vec![UNREACHABLE; self.floor.len()];
        steps[start] = 0;
        let mut queue = VecDeque::from([start]);
        while let Some(tile) = queue.pop_front() {
            for side in Side::ALL {
                let Some(next) = grid.neighbour(tile, side) else {
                    continue;
                };
                if self.floor[next] && steps[next] == UNREACHABLE {
                    steps[next] = steps[tile] + 1;
                    queue.push_back(next);
                }
            }
        }
        steps
    }

    fn mundane_crossings(&self, grid: Grid) -> Crossings {
        Crossings(Side::ALL.map(|from| {
            let steps = self.steps_from(grid, grid.middle(from));
            Side::ALL.map(|to| steps[grid.middle(to)])
        }))
    }
}

struct Diagram<'a> {
    name: u8,
    rows: Vec<&'a str>,
}

impl<'a> Diagram<'a> {
    fn parse(text: &'a str) -> Self {
        let mut lines = text.lines().filter(|line| !line.is_empty());
        let header = lines.next().expect("room has a header");
        match header.as_bytes() {
            [b'"', name, b'"', b':'] => Self {
                name: *name,
                rows: lines.collect(),
            },
            _ => panic!("bad room header {header:?}"),
        }
    }
}

struct Schematic {
    grid: Grid,
    rooms: Vec<Room>,
    workshop: RoomId,
}

impl Schematic {
    fn parse(input: &str) -> Self {
        let diagrams: Vec<Diagram> = input.split("Room ").skip(1).map(Diagram::parse).collect();
        let size = diagrams
            .first()
            .expect("the schematic has rooms")
            .rows
            .len()
            / 2;
        let grid = Grid { size };
        let mut by_name = [None; 256];
        for (index, diagram) in diagrams.iter().enumerate() {
            by_name[usize::from(diagram.name)] = Some(RoomId(index));
        }
        let index = |name: u8| {
            by_name[usize::from(name)]
                .unwrap_or_else(|| panic!("no room named {:?}", char::from(name)))
        };
        let rooms = diagrams
            .iter()
            .map(|Diagram { name, rows }| {
                assert!(
                    rows.len() == 2 * size && rows.iter().all(|row| row.len() == size),
                    "room {:?} must be two diagrams of the same size as the others",
                    char::from(*name)
                );
                let (recursive, mundane) = rows.split_at(size);
                let floor: Vec<bool> = mundane.concat().bytes().map(|tile| tile == b'.').collect();
                for side in Side::ALL {
                    assert!(
                        (0..size)
                            .all(|offset| floor[grid.edge(side, offset)] == (offset == size / 2)),
                        "room {:?} must have one doorway, in the middle of each wall",
                        char::from(*name)
                    );
                }
                Room {
                    recursive: recursive.concat().bytes().map(index).collect(),
                    floor,
                }
            })
            .collect();
        Self {
            grid,
            rooms,
            workshop: index(WORKSHOP_ROOM),
        }
    }

    fn routes(&self, below: &[Crossings]) -> Vec<Routes> {
        self.rooms
            .iter()
            .map(|room| {
                Plan {
                    grid: self.grid,
                    blocks: &room.recursive,
                    below,
                }
                .routes()
            })
            .collect()
    }

    fn fewest_steps(&self, expansions: usize) -> u64 {
        let mut crossings: Vec<Crossings> = self
            .rooms
            .iter()
            .map(|room| room.mundane_crossings(self.grid))
            .collect();
        let mut routes = self.routes(&crossings);
        for _ in 0..=expansions {
            let expanded: Vec<Crossings> = routes
                .iter()
                .map(|routes| routes.crossings(&crossings))
                .collect();
            let same_connections = expanded
                .iter()
                .zip(&crossings)
                .all(|(expanded, below)| expanded.connections() == below.connections());
            // Routes depend only on which doors connect one level down.
            if !same_connections {
                routes = self.routes(&expanded);
            }
            crossings = expanded;
        }
        match crossings.as_slice()[self.workshop].between(Side::West, Side::East) {
            UNREACHABLE => panic!("the receiving department cannot be reached"),
            steps => steps,
        }
    }
}

fn part1(input: &str) -> u64 {
    Schematic::parse(input).fewest_steps(EXPANSIONS)
}

fn main() {
    println!("Part 1 test 1: {}", part1(TEST_INPUT_1));
    println!("Part 1 test 2: {}", part1(TEST_INPUT_2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1_part1() {
        assert_eq!(part1(TEST_INPUT_1), 19_472_200);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 885_753_094_264_864);
    }
}
