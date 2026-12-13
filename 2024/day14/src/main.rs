const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const TREE_RUN: u32 = 21;
const SEARCH_LIMIT: i32 = 10000;

struct Robot {
    x: i32,
    y: i32,
    vx: i32,
    vy: i32,
}

struct Room {
    robots: Vec<Robot>,
    width: i32,
    height: i32,
}

impl Robot {
    fn parse(line: &str) -> Robot {
        let (pos, vel) = line
            .split_once(' ')
            .expect("a robot line has a space between p and v");
        let (x, y) = pos[2..].split_once(',').expect("the position is 'x,y'");
        let (vx, vy) = vel[2..].split_once(',').expect("the velocity is 'x,y'");
        Robot {
            x: x.parse().expect("x is an integer"),
            y: y.parse().expect("y is an integer"),
            vx: vx.parse().expect("vx is an integer"),
            vy: vy.parse().expect("vy is an integer"),
        }
    }

    fn at(&self, t: i32, room: &Room) -> (i32, i32) {
        (
            (self.x + self.vx * t).rem_euclid(room.width),
            (self.y + self.vy * t).rem_euclid(room.height),
        )
    }
}

impl Room {
    fn parse(input: &str) -> Room {
        let mut lines = input.lines();
        let (width, height) = lines
            .next()
            .expect("input starts with the room size")
            .split_once(',')
            .expect("the room size is 'width,height'");
        let room = Room {
            robots: lines.map(Robot::parse).collect(),
            width: width.parse().expect("width is an integer"),
            height: height.parse().expect("height is an integer"),
        };
        assert!(
            room.width <= 128,
            "room width {} must fit in a u128 row",
            room.width
        );
        room
    }

    fn safety_factor(&self, t: i32) -> i32 {
        let mut quadrants = [0; 4];
        let mid_x = self.width / 2;
        let mid_y = self.height / 2;
        for robot in &self.robots {
            let (x, y) = robot.at(t, self);
            if x == mid_x || y == mid_y {
                continue;
            }
            quadrants[usize::from(x > mid_x) + 2 * usize::from(y > mid_y)] += 1;
        }
        quadrants.iter().product()
    }

    #[expect(
        clippy::cast_sign_loss,
        reason = "Robot::at wraps coordinates into [0, size) and size is positive, so the casts are non-negative and sit in the per-robot hot loop"
    )]
    fn rows_may_hold_run(&self, t: i32) -> bool {
        let mut counts = vec![0u32; self.height as usize];
        for robot in &self.robots {
            counts[robot.at(t, self).1 as usize] += 1;
        }
        counts.iter().any(|&count| count >= TREE_RUN)
    }

    #[expect(
        clippy::cast_sign_loss,
        reason = "Robot::at wraps coordinates into [0, size) and size is positive, so the casts are non-negative and sit in the per-robot hot loop"
    )]
    fn has_run(&self, t: i32) -> bool {
        let mut rows = vec![0u128; self.height as usize];
        for robot in &self.robots {
            let (x, y) = robot.at(t, self);
            rows[y as usize] |= 1 << x;
        }
        rows.iter().any(|&row| {
            let pair = row & (row >> 1);
            let quad = pair & (pair >> 2);
            let octet = quad & (quad >> 4);
            let sixteen = octet & (octet >> 8);
            sixteen & (quad >> 16) & (row >> 20) != 0
        })
    }

    #[expect(
        clippy::cast_sign_loss,
        reason = "Robot::at wraps coordinates into [0, size) and size is positive, so the casts are non-negative and sit in the per-robot hot loop"
    )]
    fn first_tree_time(&self) -> Option<i32> {
        let candidate_rows: Vec<bool> = (0..self.height)
            .map(|t| self.rows_may_hold_run(t))
            .collect();
        (1..SEARCH_LIMIT)
            .filter(|t| candidate_rows[(t % self.height) as usize])
            .find(|&t| self.has_run(t))
    }
}

fn part1(input: &str) -> i32 {
    Room::parse(input).safety_factor(100)
}

fn part2(input: &str) -> i32 {
    Room::parse(input).first_tree_time().unwrap_or(-1)
}

fn main() {
    println!("Part 1 test 1: {}", part1(TEST_INPUT_1));
    println!("Part 1 test 2: {}", part1(TEST_INPUT_2));

    println!("Part 2 test 2: {}", part2(TEST_INPUT_2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1_part1() {
        assert_eq!(part1(TEST_INPUT_1), 12);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 217_132_650);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 6516);
    }
}
