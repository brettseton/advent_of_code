use std::collections::{HashMap, HashSet};

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

#[derive(Debug)]
struct PrintQueue {
    rules: Vec<(i32, i32)>,
    updates: Vec<Vec<i32>>,
}

impl PrintQueue {
    fn parse(input: &str) -> Self {
        let mut parts = input.split("\n\n");

        let rules_str = parts.next().expect("input starts with the rules section");
        let rules: Vec<(i32, i32)> = rules_str
            .lines()
            .filter(|line| !line.is_empty())
            .map(|line| {
                let mut nums = line.split('|');
                let before = nums
                    .next()
                    .expect("every rule has a before page")
                    .parse()
                    .expect("rule pages are integers");
                let after = nums
                    .next()
                    .expect("every rule has an after page")
                    .parse()
                    .expect("rule pages are integers");
                (before, after)
            })
            .collect();

        let updates_str = parts
            .next()
            .expect("input has an updates section after the rules");
        let updates: Vec<Vec<i32>> = updates_str
            .lines()
            .filter(|line| !line.is_empty())
            .map(|line| {
                line.split(',')
                    .map(|n| n.parse().expect("update pages are integers"))
                    .collect()
            })
            .collect();

        Self { rules, updates }
    }

    fn is_valid_order(&self, update: &[i32]) -> bool {
        let positions: HashMap<i32, usize> = update
            .iter()
            .enumerate()
            .map(|(i, &num)| (num, i))
            .collect();

        for &(before, after) in &self.rules {
            if !positions.contains_key(&before) || !positions.contains_key(&after) {
                continue;
            }

            if positions[&before] >= positions[&after] {
                return false;
            }
        }
        true
    }

    fn sort_by_rules(&self, pages: &[i32]) -> Vec<i32> {
        let mut graph: HashMap<i32, Vec<i32>> = HashMap::new();
        let mut in_degree: HashMap<i32, i32> = HashMap::new();
        let pages_set: HashSet<i32> = pages.iter().copied().collect();

        for &page in pages {
            graph.entry(page).or_default();
            in_degree.insert(page, 0);
        }

        for &(before, after) in &self.rules {
            if pages_set.contains(&before) && pages_set.contains(&after) {
                graph.entry(before).or_default().push(after);
                *in_degree.entry(after).or_default() += 1;
            }
        }

        let mut result = Vec::new();
        let mut queue: Vec<i32> = in_degree
            .iter()
            .filter(|&(_, &degree)| degree == 0)
            .map(|(&node, _)| node)
            .collect();

        while let Some(node) = queue.pop() {
            result.push(node);

            if let Some(neighbors) = graph.get(&node) {
                for &next in neighbors {
                    *in_degree
                        .get_mut(&next)
                        .expect("every page in a rule has an in-degree entry") -= 1;
                    if in_degree[&next] == 0 {
                        queue.push(next);
                    }
                }
            }
        }

        result
    }

    fn sum_valid_middles(&self) -> i32 {
        let mut sum = 0;
        for update in &self.updates {
            if self.is_valid_order(update) {
                let mid_idx = update.len() / 2;
                sum += update[mid_idx];
            }
        }

        sum
    }

    fn sum_corrected_middles(&self) -> i32 {
        let mut sum = 0;
        for update in &self.updates {
            if !self.is_valid_order(update) {
                let sorted = self.sort_by_rules(update);
                let mid_idx = sorted.len() / 2;
                sum += sorted[mid_idx];
            }
        }

        sum
    }
}

fn part1(input: &str) -> i32 {
    PrintQueue::parse(input).sum_valid_middles()
}

fn part2(input: &str) -> i32 {
    PrintQueue::parse(input).sum_corrected_middles()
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
        assert_eq!(part1(TEST_INPUT_1), 143);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 5108);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 123);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 7380);
    }
}
