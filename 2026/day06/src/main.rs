use std::fmt;

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const CORNER_WIRES: u8 = 2;
const MAX_WIRES: usize = 4;
const UNREACHED: u16 = u16::MAX;
const NO_LIGHT: u16 = u16::MAX;
const PART2_ANCHORS: [(usize, Point); 3] = [
    (1, Point::new(47, 30)),
    (2, Point::new(29, 59)),
    (3, Point::new(56, 35)),
];
const PART2_LIGHT: usize = 2026;
const EXAMPLE_ANCHORS: [(usize, Point); 3] = [
    (1, Point::new(11, 20)),
    (2, Point::new(10, 22)),
    (3, Point::new(12, 20)),
];
const EXAMPLE_LIGHT: usize = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Cell {
    row: i64,
    col: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Point {
    x: i64,
    y: i64,
}

impl Point {
    const fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

#[derive(Clone, Copy)]
struct Light {
    wire_count: u8,
    neighbours: [u16; MAX_WIRES],
}

impl Default for Light {
    fn default() -> Self {
        Self {
            wire_count: 0,
            neighbours: [NO_LIGHT; MAX_WIRES],
        }
    }
}

impl Light {
    fn neighbours(&self) -> &[u16] {
        &self.neighbours[..usize::from(self.wire_count)]
    }
}

struct Wiring {
    lights: Vec<Light>,
}

impl Wiring {
    fn parse(input: &str) -> Self {
        let mut wiring = Self { lights: Vec::new() };
        let mut light = None;
        let (mut number, mut pending) = (0, false);
        for &byte in input.as_bytes() {
            match byte {
                b'0'..=b'9' => {
                    number = number * 10 + usize::from(byte - b'0');
                    pending = true;
                }
                b'-' => {
                    assert!(
                        pending && light.is_none(),
                        "misplaced '-' near light {number}"
                    );
                    light = Some(number);
                    (number, pending) = (0, false);
                }
                b',' | b'\n' => {
                    if pending {
                        let from = light.expect("every wire is listed after a light and '-'");
                        wiring.connect(from, number);
                    }
                    if byte == b'\n' {
                        light = None;
                    }
                    (number, pending) = (0, false);
                }
                b'\r' | b' ' => {}
                _ => panic!("unexpected byte {:?} in wiring", char::from(byte)),
            }
        }
        if pending {
            let from = light.expect("every wire is listed after a light and '-'");
            wiring.connect(from, number);
        }
        wiring
    }

    fn connect(&mut self, a: usize, b: usize) {
        let needed = a.max(b) + 1;
        if self.lights.len() < needed {
            let grown = needed.max(self.lights.len() * 2);
            self.lights.resize(grown, Light::default());
        }
        let id = |light: usize| u16::try_from(light).expect("light ids fit in u16");
        self.wire(a, id(b));
        self.wire(b, id(a));
    }

    fn wire(&mut self, from: usize, to: u16) {
        let light = &mut self.lights[from];
        if light.neighbours.contains(&to) {
            return;
        }
        let count = usize::from(light.wire_count);
        assert!(
            count < MAX_WIRES,
            "light {from} has more than {MAX_WIRES} wires"
        );
        light.neighbours[count] = to;
        light.wire_count += 1;
    }

    fn steps_from(&self, start: usize) -> Vec<u16> {
        let mut steps = vec![UNREACHED; self.lights.len()];
        steps[start] = 0;
        let mut queue = vec![start];
        let mut next = 0;
        while let Some(&light) = queue.get(next) {
            next += 1;
            for &neighbour in self.lights[light].neighbours() {
                let neighbour = usize::from(neighbour);
                if steps[neighbour] == UNREACHED {
                    steps[neighbour] = steps[light] + 1;
                    queue.push(neighbour);
                }
            }
        }
        steps
    }

    /// With `origin` at (0, 0) and `along` at (0, span), a light at (row, col) is
    /// `row + col` steps from `origin` and `row + span - col` steps from `along`.
    fn layout(&self) -> Layout {
        let corners: Vec<usize> = (0..self.lights.len())
            .filter(|&light| self.lights[light].wire_count == CORNER_WIRES)
            .collect();
        assert_eq!(corners.len(), 4, "a square grid has four corners");
        let from_origin = self.steps_from(corners[0]);
        let (span, along) = corners[1..]
            .iter()
            .map(|&corner| (from_origin[corner], corner))
            .min()
            .expect("three other corners");
        assert_ne!(span, UNREACHED, "corners are wired together");
        let layout = Layout {
            span: i64::from(span),
            from_along: self.steps_from(along),
            from_origin,
        };
        self.assert_is_grid(&layout);
        layout
    }

    fn assert_is_grid(&self, layout: &Layout) {
        let mut wired = 0;
        for (light, _) in self
            .lights
            .iter()
            .enumerate()
            .filter(|(_, light)| light.wire_count > 0)
        {
            wired += 1;
            let (a, b) = (layout.from_origin[light], layout.from_along[light]);
            assert!(a != UNREACHED, "light {light} is not wired to the grid");
            let (a, b) = (i64::from(a), i64::from(b));
            let on_grid = (a + b - layout.span) % 2 == 0
                && (0..=layout.span).contains(&((a + b - layout.span) / 2))
                && (0..=layout.span).contains(&((a - b + layout.span) / 2));
            assert!(on_grid, "light {light} does not sit on a square grid");
        }
        let side = layout.span + 1;
        assert_eq!(
            wired,
            side * side,
            "a {side}x{side} grid has {} lights",
            side * side
        );
    }
}

struct Layout {
    span: i64,
    from_origin: Vec<u16>,
    from_along: Vec<u16>,
}

impl Layout {
    fn cell(&self, light: usize) -> Option<Cell> {
        let a = *self.from_origin.get(light).filter(|&&a| a != UNREACHED)?;
        let (a, b) = (i64::from(a), i64::from(self.from_along[light]));
        Some(Cell {
            row: (a + b - self.span) / 2,
            col: (a - b + self.span) / 2,
        })
    }

    fn cell_of(&self, light: usize) -> Cell {
        self.cell(light)
            .unwrap_or_else(|| panic!("light {light} is not on the grid"))
    }

    fn light_at(&self, cell: Cell) -> usize {
        (0..self.from_origin.len())
            .find(|&light| self.cell(light) == Some(cell))
            .unwrap_or_else(|| panic!("no light at {cell:?}"))
    }

    fn centre(&self) -> usize {
        assert!(self.span % 2 == 0, "a grid with an even side has no centre");
        let middle = self.span / 2;
        self.light_at(Cell {
            row: middle,
            col: middle,
        })
    }

    fn placement(&self, anchors: &[(usize, Point); 3]) -> Placement {
        let (first, at) = anchors[0];
        let fits: Vec<Placement> = Orientation::all()
            .map(|orientation| {
                let turned = orientation.apply(self.cell_of(first));
                Placement {
                    orientation,
                    offset: Point::new(at.x - turned.x, at.y - turned.y),
                }
            })
            .filter(|placement| {
                anchors
                    .iter()
                    .all(|&(light, at)| placement.locate(self.cell_of(light)) == at)
            })
            .collect();
        assert_eq!(fits.len(), 1, "anchors must fix exactly one orientation");
        fits[0]
    }

    fn locate(&self, anchors: &[(usize, Point); 3], light: usize) -> Point {
        self.placement(anchors).locate(self.cell_of(light))
    }
}

#[derive(Clone, Copy)]
struct Orientation {
    transpose: bool,
    flip_x: bool,
    flip_y: bool,
}

impl Orientation {
    fn all() -> impl Iterator<Item = Self> {
        (0..8).map(|bits| Self {
            transpose: bits & 1 != 0,
            flip_x: bits & 2 != 0,
            flip_y: bits & 4 != 0,
        })
    }

    fn apply(self, Cell { row, col }: Cell) -> Point {
        let (x, y) = if self.transpose {
            (col, row)
        } else {
            (row, col)
        };
        Point::new(
            if self.flip_x { -x } else { x },
            if self.flip_y { -y } else { y },
        )
    }
}

#[derive(Clone, Copy)]
struct Placement {
    orientation: Orientation,
    offset: Point,
}

impl Placement {
    fn locate(self, cell: Cell) -> Point {
        let turned = self.orientation.apply(cell);
        Point::new(turned.x + self.offset.x, turned.y + self.offset.y)
    }
}

fn part1(input: &str) -> usize {
    Wiring::parse(input).layout().centre()
}

fn part2(input: &str) -> String {
    Wiring::parse(input)
        .layout()
        .locate(&PART2_ANCHORS, PART2_LIGHT)
        .to_string()
}

fn main() {
    println!("Part 1 test 1: {}", part1(TEST_INPUT_1));
    println!("Part 1 test 2: {}", part1(TEST_INPUT_2));

    let example = Wiring::parse(TEST_INPUT_1).layout();
    println!(
        "Part 2 test 1: {}",
        example.locate(&EXAMPLE_ANCHORS, EXAMPLE_LIGHT)
    );
    println!("Part 2 test 2: {}", part2(TEST_INPUT_2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1_part1() {
        assert_eq!(part1(TEST_INPUT_1), 6);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 1676);
    }

    #[test]
    fn test1_part2() {
        let layout = Wiring::parse(TEST_INPUT_1).layout();
        assert_eq!(
            layout.locate(&EXAMPLE_ANCHORS, EXAMPLE_LIGHT),
            Point::new(12, 22)
        );
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), "38,52");
    }
}
