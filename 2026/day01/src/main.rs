const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const PICK: usize = 3;

/// Distinct container IDs, least common first.
struct FrequencyRanking(Vec<u64>);

impl FrequencyRanking {
    fn parse(input: &str) -> Self {
        let mut counts: Vec<u32> = Vec::new();
        for line in input.lines() {
            let id: usize = line
                .trim()
                .parse()
                .unwrap_or_else(|_| panic!("bad container ID {line:?}"));
            if id >= counts.len() {
                counts.resize(id + 1, 0);
            }
            counts[id] += 1;
        }
        let mut ranked: Vec<(u32, u64)> = counts
            .into_iter()
            .enumerate()
            .filter(|&(_, count)| count > 0)
            .map(|(id, count)| (count, id as u64))
            .collect();
        ranked.sort_unstable();
        Self(ranked.into_iter().map(|(_, id)| id).collect())
    }

    fn least_common(&self, n: usize) -> impl Iterator<Item = u64> + '_ {
        self.0.iter().copied().take(n)
    }

    fn most_common(&self, n: usize) -> impl Iterator<Item = u64> + '_ {
        self.0.iter().copied().rev().take(n)
    }
}

fn part1(input: &str) -> u64 {
    FrequencyRanking::parse(input).most_common(PICK).product()
}

fn part2(input: &str) -> u64 {
    FrequencyRanking::parse(input).least_common(PICK).product()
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
        assert_eq!(part1(TEST_INPUT_1), 186276);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 125968030);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 193050);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 40129375);
    }
}
