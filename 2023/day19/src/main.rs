use std::str::FromStr;

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

#[derive(Clone)]
struct PartRange {
    start_x: usize,
    finish_x: usize,
    start_m: usize,
    finish_m: usize,
    start_a: usize,
    finish_a: usize,
    start_s: usize,
    finish_s: usize,
    start_label: String,
}

impl PartRange {
    fn full() -> Self {
        Self {
            start_x: 1,
            finish_x: 4000,
            start_m: 1,
            finish_m: 4000,
            start_a: 1,
            finish_a: 4000,
            start_s: 1,
            finish_s: 4000,
            start_label: "in".to_string(),
        }
    }

    fn get_range(&self, s: &str) -> (usize, usize) {
        match s {
            "x" => (self.start_x, self.finish_x),
            "m" => (self.start_m, self.finish_m),
            "a" => (self.start_a, self.finish_a),
            "s" => (self.start_s, self.finish_s),
            _ => panic!("no char"),
        }
    }

    fn set_start(&mut self, s: &str, v: usize) {
        match s {
            "x" => self.start_x = v,
            "m" => self.start_m = v,
            "a" => self.start_a = v,
            "s" => self.start_s = v,
            _ => panic!("no char"),
        }
    }

    fn set_finish(&mut self, s: &str, v: usize) {
        match s {
            "x" => self.finish_x = v,
            "m" => self.finish_m = v,
            "a" => self.finish_a = v,
            "s" => self.finish_s = v,
            _ => panic!("no char"),
        }
    }
}

struct Machine {
    workflows: Vec<Workflow>,
    input_conditions: Vec<Vec<(String, usize)>>,
}

impl Machine {
    fn parse(input: &str) -> Self {
        let mut split = input.split("\n\n");

        let workflows: Vec<Workflow> = split
            .nth(0)
            .unwrap()
            .lines()
            .filter(|s| !s.is_empty())
            .map(Workflow::parse)
            .collect();
        let input_conditions: Vec<Vec<(String, usize)>> = split
            .nth(0)
            .unwrap()
            .lines()
            .map(|s| {
                s.trim_start_matches('{')
                    .trim_end_matches('}')
                    .split(',')
                    .map(|n| {
                        let mut split = n.split('=');
                        (
                            split.next().unwrap().to_string(),
                            usize::from_str(split.next().unwrap()).unwrap(),
                        )
                    })
                    .collect::<Vec<(String, usize)>>()
            })
            .collect();

        Self {
            workflows,
            input_conditions,
        }
    }

    fn get_accepted_sum(&self) -> usize {
        let mut sum = 0;

        for input_condition in self.input_conditions.iter() {
            if self.is_accepted(input_condition) {
                sum += input_condition.iter().map(|x| x.1).sum::<usize>();
            }
        }

        sum
    }

    fn is_accepted(&self, input_condition: &[(String, usize)]) -> bool {
        let mut current_label = "in";

        while let Some(workflow) = self.workflows.iter().find(|&x| x.label == current_label) {
            for rule in workflow.rules.iter() {
                if rule.1.is_none() {
                    current_label = rule.0.as_str();
                    break;
                }

                if let [label_str, amount_str] =
                    &rule.0.split('<').map(String::from).collect::<Vec<String>>()[..]
                {
                    let input_value = match input_condition.iter().find(|&x| x.0.eq(label_str)) {
                        Some(x) => x.1,
                        None => 0,
                    };

                    let amount = usize::from_str(amount_str).unwrap();

                    if input_value < amount {
                        current_label = rule.1.as_ref().unwrap();
                        break;
                    }
                }

                if let [label_str, amount_str] =
                    &rule.0.split('>').map(String::from).collect::<Vec<String>>()[..]
                {
                    let input_value = match input_condition.iter().find(|&x| x.0.eq(label_str)) {
                        Some(x) => x.1,
                        None => 0,
                    };

                    let amount = usize::from_str(amount_str).unwrap();

                    if input_value > amount {
                        current_label = rule.1.as_ref().unwrap();
                        break;
                    }
                }
            }
        }

        current_label == "A"
    }

    fn get_full_range_sum(&self) -> usize {
        self.get_accepted_sum_range(&[PartRange::full()])
    }

    fn get_accepted_sum_range(&self, part_ranges: &[PartRange]) -> usize {
        let mut queue: Vec<PartRange> = part_ranges.to_vec();
        let mut result: Vec<PartRange> = vec![];

        while let Some(part_range) = queue.pop() {
            let workflow = self
                .workflows
                .iter()
                .find(|&x| x.label == part_range.start_label);

            if workflow.is_none() {
                result.push(part_range);
                continue;
            }

            for rule in workflow.unwrap().rules.iter() {
                if rule.1.is_none() {
                    let mut part = part_range.clone();
                    part.start_label = rule.0.to_string();
                    queue.push(part);
                    break;
                }

                if let [rule_variable_str, amount_str] =
                    &rule.0.split('<').map(String::from).collect::<Vec<String>>()[..]
                {
                    let rule_amount = usize::from_str(amount_str).unwrap();

                    let (start_range, end_range) = part_range.get_range(rule_variable_str);

                    // Split range
                    if rule_amount > start_range && rule_amount < end_range {
                        let mut part1 = part_range.clone();
                        part1.set_finish(rule_variable_str, rule_amount - 1);
                        part1.start_label = rule.1.as_ref().unwrap().to_string();
                        queue.push(part1);

                        let mut part2 = part_range.clone();
                        part2.set_start(rule_variable_str, rule_amount);
                        part2.start_label = part_range.start_label.to_string();
                        queue.push(part2);

                        break;
                    } else if end_range < rule_amount {
                        let mut part = part_range.clone();
                        part.start_label = rule.1.as_ref().unwrap().to_string();
                        queue.push(part);
                        break;
                    }
                }

                if let [rule_variable_str, amount_str] =
                    &rule.0.split('>').map(String::from).collect::<Vec<String>>()[..]
                {
                    let rule_amount = usize::from_str(amount_str).unwrap();

                    let (start_range, end_range) = part_range.get_range(rule_variable_str);
                    // Split range
                    if rule_amount > start_range && rule_amount < end_range {
                        let mut part1 = part_range.clone();
                        part1.set_finish(rule_variable_str, rule_amount);
                        part1.start_label = part_range.start_label.to_string();
                        queue.push(part1);

                        let mut part2 = part_range.clone();
                        part2.set_start(rule_variable_str, rule_amount + 1);
                        part2.start_label = rule.1.as_ref().unwrap().to_string();
                        queue.push(part2);

                        break;
                    } else if start_range > rule_amount {
                        let mut part = part_range.clone();
                        part.start_label = rule.1.as_ref().unwrap().to_string();
                        queue.push(part);
                        break;
                    }
                }
            }
        }

        result
            .iter()
            .map(|x| {
                if x.start_label == "A" {
                    (x.finish_x - x.start_x + 1)
                        * (x.finish_m - x.start_m + 1)
                        * (x.finish_a - x.start_a + 1)
                        * (x.finish_s - x.start_s + 1)
                } else {
                    0
                }
            })
            .sum::<usize>()
    }
}

struct Workflow {
    label: String,
    rules: Vec<(String, Option<String>)>,
}

impl Workflow {
    fn parse(input: &str) -> Self {
        let mut split = input.split('{');

        let label = split.next().unwrap().to_string();
        let rules = split
            .next()
            .unwrap()
            .trim_end_matches('}')
            .split(',')
            .map(|rule| {
                let mut split = rule.split(':');

                let condition = split.next().unwrap().to_string();
                let destination = split.next().map(|s| s.to_string());

                (condition, destination)
            })
            .collect();

        Self { label, rules }
    }
}

fn part1(input: &str) -> usize {
    Machine::parse(input).get_accepted_sum()
}

fn part2(input: &str) -> usize {
    Machine::parse(input).get_full_range_sum()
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
        assert_eq!(part1(TEST_INPUT_1), 19114);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 480738);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 167409079868000);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 131550418841958);
    }
}
