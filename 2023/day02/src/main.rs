const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const RED_LIMIT: u32 = 12;
const GREEN_LIMIT: u32 = 13;
const BLUE_LIMIT: u32 = 14;

#[derive(Default)]
struct Cubes {
    red: u32,
    green: u32,
    blue: u32,
}

impl Cubes {
    fn parse(set: &str) -> Self {
        let mut cubes = Self::default();
        for roll in set.split(',') {
            let mut parts = roll.split_whitespace();
            let amount = parts
                .next()
                .expect("No roll count present")
                .parse::<u32>()
                .expect("Unable to parse roll count");
            match parts.next().expect("No color present") {
                "red" => cubes.red = amount,
                "green" => cubes.green = amount,
                "blue" => cubes.blue = amount,
                color => panic!("Unknown color {color:?}"),
            }
        }
        cubes
    }

    fn within_limits(&self) -> bool {
        self.red <= RED_LIMIT && self.green <= GREEN_LIMIT && self.blue <= BLUE_LIMIT
    }

    fn union(&self, other: &Self) -> Self {
        Self {
            red: self.red.max(other.red),
            green: self.green.max(other.green),
            blue: self.blue.max(other.blue),
        }
    }

    fn power(&self) -> u32 {
        self.red * self.green * self.blue
    }
}

struct Game {
    id: u32,
    sets: Vec<Cubes>,
}

impl Game {
    fn parse(line: &str) -> Self {
        let (header, sets) = line.split_once(':').expect("Missing ':' in game line");
        let id = header
            .split_whitespace()
            .nth(1)
            .expect("No Game Id present")
            .parse::<u32>()
            .expect("Unable to parse Game Id");
        Self {
            id,
            sets: sets.split(';').map(Cubes::parse).collect(),
        }
    }

    fn is_possible(&self) -> bool {
        self.sets.iter().all(Cubes::within_limits)
    }

    fn minimum_cubes(&self) -> Cubes {
        self.sets
            .iter()
            .fold(Cubes::default(), |acc, set| acc.union(set))
    }
}

struct Games(Vec<Game>);

impl Games {
    fn parse(input: &str) -> Self {
        Self(input.lines().map(Game::parse).collect())
    }

    fn possible_id_sum(&self) -> u32 {
        self.0
            .iter()
            .filter(|game| game.is_possible())
            .map(|game| game.id)
            .sum()
    }

    fn power_sum(&self) -> u32 {
        self.0.iter().map(|game| game.minimum_cubes().power()).sum()
    }
}

fn part1(input: &str) -> u32 {
    Games::parse(input).possible_id_sum()
}

fn part2(input: &str) -> u32 {
    Games::parse(input).power_sum()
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
        assert_eq!(part1(TEST_INPUT_1), 8);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 2285);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 2286);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 77021);
    }
}
