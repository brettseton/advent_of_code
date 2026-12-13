const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const SHORT_CHEAT: i32 = 2;

struct Track {
    width: usize,
    height: usize,
    open: Vec<bool>,
    start: usize,
    end: usize,
}

impl Track {
    fn parse(input: &str) -> Self {
        let rows: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
        let height = rows.len();
        let width = rows[0].len();
        assert!(rows.iter().all(|row| row.len() == width));
        let mut open = Vec::with_capacity(width * height);
        let mut start = None;
        let mut end = None;
        for (y, row) in rows.iter().enumerate() {
            for (x, &cell) in row.iter().enumerate() {
                match cell {
                    b'S' => start = Some(y * width + x),
                    b'E' => end = Some(y * width + x),
                    _ => {}
                }
                open.push(cell != b'#');
            }
        }
        Self {
            width,
            height,
            open,
            start: start.expect("start"),
            end: end.expect("end"),
        }
    }

    fn distances_from(&self, source: usize) -> Vec<i32> {
        let mut dist = vec![-1; self.open.len()];
        let mut queue = Vec::with_capacity(self.open.len());
        dist[source] = 0;
        queue.push(source);
        let mut head = 0;
        while head < queue.len() {
            let cell = queue[head];
            head += 1;
            let x = cell % self.width;
            let y = cell / self.width;
            let mut neighbours = [usize::MAX; 4];
            if x + 1 < self.width {
                neighbours[0] = cell + 1;
            }
            if x > 0 {
                neighbours[1] = cell - 1;
            }
            if y + 1 < self.height {
                neighbours[2] = cell + self.width;
            }
            if y > 0 {
                neighbours[3] = cell - self.width;
            }
            for next in neighbours {
                if next != usize::MAX && self.open[next] && dist[next] < 0 {
                    dist[next] = dist[cell] + 1;
                    queue.push(next);
                }
            }
        }
        dist
    }

    fn count_cheats(&self, time_limit: i32, distance: i32) -> i32 {
        let from_start = self.distances_from(self.start);
        let from_end = self.distances_from(self.end);
        let total = from_end[self.start];
        let reach = distance as isize;
        let mut cheats = 0;
        for cell in 0..self.open.len() {
            if from_start[cell] < 0 || from_start[cell] + from_end[cell] != total {
                continue;
            }
            let x = (cell % self.width) as isize;
            let y = (cell / self.width) as isize;
            let budget = total - time_limit - from_start[cell];
            for dy in (-reach).max(-y)..=reach.min(self.height as isize - 1 - y) {
                let span = reach - dy.abs();
                let row = ((y + dy) as usize) * self.width;
                for dx in (-span).max(-x)..=span.min(self.width as isize - 1 - x) {
                    let to = from_end[row + (x + dx) as usize];
                    if to >= 0 && to + (dx.abs() + dy.abs()) as i32 <= budget {
                        cheats += 1;
                    }
                }
            }
        }
        cheats
    }
}

fn part1(input: &str, time_limit: i32) -> i32 {
    Track::parse(input).count_cheats(time_limit, SHORT_CHEAT)
}

fn part2(input: &str, time_limit: i32, distance: i32) -> i32 {
    Track::parse(input).count_cheats(time_limit, distance)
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
        assert_eq!(part2(TEST_INPUT_1, 20, 2), 5);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part2(TEST_INPUT_2, 100, 2), 1499);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1, 74, 6), 1);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2, 100, 20), 1027164);
    }
}
