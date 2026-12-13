use std::collections::{HashMap, HashSet};

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");
const TEST_INPUT_3: &str = include_str!("../input/test3.txt");

struct Network<'a>(HashMap<&'a str, Vec<&'a str>>);

impl<'a> Network<'a> {
    fn parse(input: &'a str) -> Self {
        let mut graph = HashMap::new();
        for line in input.lines() {
            let parts: Vec<&str> = line.split(':').collect();
            if parts.len() != 2 {
                continue;
            }
            let device = parts[0].trim();
            let outputs: Vec<&str> = parts[1].split_whitespace().collect();
            graph.insert(device, outputs);
        }
        Self(graph)
    }

    fn count_paths(&self, current: &str, target: &str, visited: &mut HashSet<String>) -> i32 {
        if current == target {
            return 1;
        }

        let key = current.to_string();
        if visited.contains(&key) {
            return 0;
        }

        visited.insert(key.clone());
        let mut count = 0;

        if let Some(neighbors) = self.0.get(current) {
            for neighbor in neighbors {
                count += self.count_paths(neighbor, target, visited);
            }
        }

        visited.remove(&key);
        count
    }

    fn count_paths_memoized(
        &self,
        start: &str,
        target: &str,
        visited: &mut HashSet<String>,
        memo: &mut HashMap<String, i128>,
    ) -> i128 {
        if start == target {
            return 1;
        }

        let key = start.to_string();
        if let Some(&cached) = memo.get(&key) {
            return cached;
        }

        if visited.contains(&key) {
            return 0;
        }

        visited.insert(key.clone());
        let mut count = 0i128;

        if let Some(neighbors) = self.0.get(start) {
            for neighbor in neighbors {
                count += self.count_paths_memoized(neighbor, target, visited, memo);
            }
        }

        visited.remove(&key);
        memo.insert(key, count);
        count
    }

    fn segment_paths(&self, start: &str, target: &str) -> i128 {
        let mut memo = HashMap::new();
        let mut visited = HashSet::new();
        self.count_paths_memoized(start, target, &mut visited, &mut memo)
    }

    fn you_to_out_paths(&self) -> i32 {
        self.count_paths("you", "out", &mut HashSet::new())
    }

    fn server_paths_through_dac_and_fft(&self) -> i64 {
        if !self.0.contains_key("svr") || !self.0.contains_key("dac") || !self.0.contains_key("fft")
        {
            return 0;
        }

        let dac_out = self.segment_paths("dac", "out");
        let fft_dac = self.segment_paths("fft", "dac");
        let svr_fft = self.segment_paths("svr", "fft");
        let fft_out = self.segment_paths("fft", "out");
        let dac_fft = self.segment_paths("dac", "fft");
        let svr_dac = self.segment_paths("svr", "dac");

        i64::try_from((svr_dac * dac_fft * fft_out) + (svr_fft * fft_dac * dac_out))
            .expect("path count fits in i64")
    }
}

fn part1(input: &str) -> i32 {
    Network::parse(input).you_to_out_paths()
}

fn part2(input: &str) -> i64 {
    Network::parse(input).server_paths_through_dac_and_fft()
}

fn main() {
    println!("Part 1 test 1: {}", part1(TEST_INPUT_1));
    println!("Part 1 test 2: {}", part1(TEST_INPUT_2));

    println!("Part 2 test 1: {}", part2(TEST_INPUT_1));
    println!("Part 2 test 2: {}", part2(TEST_INPUT_2));
    println!("Part 2 test 3: {}", part2(TEST_INPUT_3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1_part1() {
        assert_eq!(part1(TEST_INPUT_1), 5);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 649);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 0);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 458_948_453_421_420);
    }

    #[test]
    fn test3_part2() {
        assert_eq!(part2(TEST_INPUT_3), 2);
    }
}
