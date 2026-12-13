const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

struct ScratchCard {
    overlap_count: usize,
    points: usize,
}

impl ScratchCard {
    fn parse(line: &str) -> Self {
        let (header, numbers) = line.split_once(':').expect("Missing ':' in card line");
        header
            .split_whitespace()
            .nth(1)
            .expect("No Game Id present")
            .parse::<usize>()
            .expect("Unable to parse Game Id");

        let (winning_str, number_str) = numbers.split_once('|').expect("Missing '|' in card line");
        let winning_numbers: Vec<u32> = winning_str
            .split_whitespace()
            .map(|x| x.parse().expect("Unable to parse winning number"))
            .collect();
        let overlap_count = number_str
            .split_whitespace()
            .map(|x| x.parse::<u32>().expect("Unable to parse numbers"))
            .filter(|value| winning_numbers.contains(value))
            .count();

        let points = match overlap_count {
            0 => 0,
            len => 2_usize.pow(u32::try_from(len - 1).expect("overlap count is small")),
        };

        Self {
            overlap_count,
            points,
        }
    }
}

struct Game {
    scratch_cards: Vec<ScratchCard>,
}

impl Game {
    fn parse(input: &str) -> Self {
        Self {
            scratch_cards: input.lines().map(ScratchCard::parse).collect(),
        }
    }

    fn total_points(&self) -> usize {
        self.scratch_cards.iter().map(|x| x.points).sum()
    }

    fn total_cards(&self) -> usize {
        let mut duplicates = vec![1_usize; self.scratch_cards.len()];
        for (index, card) in self.scratch_cards.iter().enumerate() {
            for i in 1..=card.overlap_count {
                duplicates[index + i] += duplicates[index];
            }
        }
        duplicates.iter().sum()
    }
}

fn part1(input: &str) -> usize {
    Game::parse(input).total_points()
}

fn part2(input: &str) -> usize {
    Game::parse(input).total_cards()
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
        assert_eq!(part1(TEST_INPUT_1), 13);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 23441);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 30);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 5_923_918);
    }
}
