const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");
const TEST_INPUT_3: &str = include_str!("../input/test3.txt");
const TEST_INPUT_4: &str = include_str!("../input/test4.txt");

struct Race {
    time: usize,
    distance: usize,
}

impl Race {
    fn win_count(&self) -> usize {
        let b = self.time as f32;
        let c = self.distance as f32;

        let mut l = ((b - f32::sqrt(b * b - 4.0 * c)) / 2.0).ceil() as usize;

        if (self.time - l) * l <= self.distance {
            l += 1;
        }
        let mid = self.time / 2;
        match self.time % 2 {
            0 => (mid - l + 1) * 2 - 1,
            1 => (mid - l + 1) * 2,
            _ => 0,
        }
    }
}

struct Game {
    races: Vec<Race>,
}

impl Game {
    fn parse(input: &str) -> Self {
        let mut lines = input.lines();
        let mut numbers = |what: &str| -> Vec<usize> {
            lines
                .next()
                .expect("definitely a game")
                .split_whitespace()
                .skip(1)
                .map(|x| {
                    x.parse()
                        .unwrap_or_else(|_| panic!("all {what} are numbers"))
                })
                .collect()
        };
        let times = numbers("times");
        let distances = numbers("distances");
        Self {
            races: times
                .into_iter()
                .zip(distances)
                .map(|(time, distance)| Race { time, distance })
                .collect(),
        }
    }

    fn merged(self) -> Self {
        let join = |value: fn(&Race) -> usize| -> usize {
            self.races
                .iter()
                .map(|race| value(race).to_string())
                .collect::<String>()
                .parse()
                .expect("merged number")
        };
        Self {
            races: vec![Race {
                time: join(|race| race.time),
                distance: join(|race| race.distance),
            }],
        }
    }

    fn win_product(&self) -> usize {
        self.races.iter().fold(1, |acc, e| acc * e.win_count())
    }
}

fn part1(input: &str) -> usize {
    Game::parse(input).win_product()
}

fn part2(input: &str) -> usize {
    Game::parse(input).merged().win_product()
}

fn main() {
    println!("Part 1 test 1: {}", part1(TEST_INPUT_1));
    println!("Part 1 test 2: {}", part1(TEST_INPUT_2));

    println!("Part 2 test 3: {}", part2(TEST_INPUT_3));
    println!("Part 2 test 4: {}", part2(TEST_INPUT_4));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1_part1() {
        assert_eq!(part1(TEST_INPUT_1), 288);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 861300);
    }

    #[test]
    fn test3_part2() {
        assert_eq!(part2(TEST_INPUT_3), 71503);
    }

    #[test]
    fn test4_part2() {
        assert_eq!(part2(TEST_INPUT_4), 28101347);
    }
}
