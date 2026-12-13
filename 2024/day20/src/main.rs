const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const SHORT_CHEAT: usize = 2;

#[derive(Clone, Copy, PartialEq)]
struct Point {
    x: usize,
    y: usize,
}

impl Point {
    fn neighbours(self) -> [Point; 4] {
        let Point { x, y } = self;
        [
            Point { x: x + 1, y },
            Point { x: x - 1, y },
            Point { x, y: y + 1 },
            Point { x, y: y - 1 },
        ]
    }
}

struct Racetrack {
    width: usize,
    height: usize,
    path: Vec<Point>,
}

impl Racetrack {
    fn parse(input: &str) -> Self {
        let rows: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
        let find = |target: u8| {
            rows.iter()
                .enumerate()
                .find_map(|(y, row)| {
                    row.iter()
                        .position(|&c| c == target)
                        .map(|x| Point { x, y })
                })
                .expect("marker on the track")
        };
        let open = |p: Point| rows[p.y][p.x] != b'#';
        let (start, end) = (find(b'S'), find(b'E'));
        let mut path = vec![start];
        let mut previous = start;
        let mut current = start;
        while current != end {
            let next = current
                .neighbours()
                .into_iter()
                .find(|&p| p != previous && open(p))
                .expect("the track continues to the end");
            previous = current;
            current = next;
            path.push(current);
        }
        let open_cells = rows
            .iter()
            .flat_map(|row| row.iter())
            .filter(|&&c| c != b'#')
            .count();
        assert_eq!(path.len(), open_cells, "the track is a single corridor");
        i16::try_from(path.len()).expect("the path length fits in i16");
        Self {
            width: rows[0].len(),
            height: rows.len(),
            path,
        }
    }

    fn count_cheats(&self, time_limit: usize, distance: usize) -> usize {
        let stride = self.width + distance;
        let mut steps = vec![-1i16; stride * self.height];
        for (step, p) in self.path.iter().enumerate() {
            steps[p.y * stride + p.x] = i16::try_from(step).expect("path is shorter than i16::MAX");
        }
        let reach = isize::try_from(distance).expect("distance fits in isize");
        let signed_stride = isize::try_from(stride).expect("stride fits in isize");
        let forward = (1..=reach)
            .map(|dx| (0, dx))
            .chain((1..=reach).flat_map(|dy| (dy - reach..=reach - dy).map(move |dx| (dy, dx))));
        forward
            .map(|(dy, dx)| {
                let offset =
                    usize::try_from(dy * signed_stride + dx).expect("forward offsets are positive");
                let detour = usize::try_from(dy + dx.abs()).expect("detour is positive");
                let needed = i16::try_from(time_limit + detour).expect("needed fits in i16");
                steps
                    .iter()
                    .zip(&steps[offset..])
                    .map(|(&a, &b)| u32::from(a >= 0 && b >= 0 && (a - b).abs() >= needed))
                    .sum::<u32>() as usize
            })
            .sum()
    }
}

fn part1(input: &str, time_limit: usize) -> usize {
    Racetrack::parse(input).count_cheats(time_limit, SHORT_CHEAT)
}

fn part2(input: &str, time_limit: usize, distance: usize) -> usize {
    Racetrack::parse(input).count_cheats(time_limit, distance)
}

fn main() {
    println!("Part 1 test 1: {}", part1(TEST_INPUT_1, 20));
    println!("Part 1 test 2: {}", part1(TEST_INPUT_2, 100));

    println!("Part 2 test 1: {}", part2(TEST_INPUT_1, 74, 6));
    println!("Part 2 test 2: {}", part2(TEST_INPUT_2, 100, 20));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1_part1() {
        assert_eq!(part1(TEST_INPUT_1, 20), 5);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2, 100), 1499);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1, 74, 6), 1);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2, 100, 20), 1_027_164);
    }
}
