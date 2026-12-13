use std::str::FromStr;

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

#[derive(Clone, Copy)]
struct PartRange<'a> {
    ranges: [(usize, usize); 4],
    start_label: &'a str,
}

impl PartRange<'_> {
    fn full() -> Self {
        Self {
            ranges: [(1, 4000); 4],
            start_label: "in",
        }
    }

    fn variable_index(s: &str) -> usize {
        match s {
            "x" => 0,
            "m" => 1,
            "a" => 2,
            "s" => 3,
            _ => panic!("no char"),
        }
    }

    fn volume(&self) -> usize {
        self.ranges
            .iter()
            .map(|(start, finish)| finish - start + 1)
            .product()
    }
}

#[derive(Clone, Copy)]
struct Condition {
    variable: usize,
    is_less: bool,
    amount: usize,
}

#[derive(Clone, Copy)]
struct Rule<'a> {
    condition: Option<Condition>,
    destination: &'a str,
}

impl<'a> Rule<'a> {
    fn parse(input: &'a str) -> Self {
        let Some((condition, destination)) = input.split_once(':') else {
            return Self {
                condition: None,
                destination: input,
            };
        };

        let (variable, is_less, amount) = if let Some((v, a)) = condition.split_once('<') {
            (v, true, a)
        } else {
            let (v, a) = condition.split_once('>').expect("comparison");
            (v, false, a)
        };

        Self {
            condition: Some(Condition {
                variable: PartRange::variable_index(variable),
                is_less,
                amount: usize::from_str(amount).expect("rule amount is a number"),
            }),
            destination,
        }
    }
}

struct Machine<'a> {
    workflows: Vec<Workflow<'a>>,
    rules: Vec<Rule<'a>>,
    input_conditions: Vec<[usize; 4]>,
}

impl<'a> Machine<'a> {
    fn parse(input: &'a str) -> Self {
        let mut split = input.split("\n\n");

        let mut rules = Vec::new();
        let workflows: Vec<Workflow> = split
            .nth(0)
            .expect("input has a workflows section")
            .lines()
            .filter(|s| !s.is_empty())
            .map(|line| Workflow::parse(line, &mut rules))
            .collect();
        let input_conditions: Vec<[usize; 4]> = split
            .nth(0)
            .expect("input has a parts section")
            .lines()
            .map(|s| {
                let mut values = [0; 4];
                for n in s.trim_start_matches('{').trim_end_matches('}').split(',') {
                    let (name, value) = n.split_once('=').expect("each part rating is name=value");
                    values[PartRange::variable_index(name)] =
                        usize::from_str(value).expect("part rating is a number");
                }
                values
            })
            .collect();

        Self {
            workflows,
            rules,
            input_conditions,
        }
    }

    fn get_accepted_sum(&self) -> usize {
        self.input_conditions
            .iter()
            .filter(|input_condition| self.is_accepted(input_condition))
            .map(|input_condition| input_condition.iter().sum::<usize>())
            .sum()
    }

    fn is_accepted(&self, input_condition: &[usize; 4]) -> bool {
        let mut current_label = "in";

        while let Some(workflow) = self.workflows.iter().find(|&x| x.label == current_label) {
            for rule in &self.rules[workflow.rules.clone()] {
                let Some(condition) = rule.condition else {
                    current_label = rule.destination;
                    break;
                };

                let input_value = input_condition[condition.variable];
                let matched = if condition.is_less {
                    input_value < condition.amount
                } else {
                    input_value > condition.amount
                };

                if matched {
                    current_label = rule.destination;
                    break;
                }
            }
        }

        current_label == "A"
    }

    fn get_full_range_sum(&self) -> usize {
        self.get_accepted_sum_range(&[PartRange::full()])
    }

    fn get_accepted_sum_range(&self, part_ranges: &[PartRange<'a>]) -> usize {
        let mut queue: Vec<PartRange> = part_ranges.to_vec();
        let mut sum = 0;

        while let Some(part_range) = queue.pop() {
            let Some(workflow) = self
                .workflows
                .iter()
                .find(|&x| x.label == part_range.start_label)
            else {
                if part_range.start_label == "A" {
                    sum += part_range.volume();
                }
                continue;
            };

            for rule in &self.rules[workflow.rules.clone()] {
                let Some(condition) = rule.condition else {
                    queue.push(PartRange {
                        start_label: rule.destination,
                        ..part_range
                    });
                    break;
                };

                let (start_range, end_range) = part_range.ranges[condition.variable];
                let amount = condition.amount;

                if amount > start_range && amount < end_range {
                    let mut part1 = part_range;
                    let mut part2 = part_range;
                    if condition.is_less {
                        part1.ranges[condition.variable].1 = amount - 1;
                        part1.start_label = rule.destination;
                        part2.ranges[condition.variable].0 = amount;
                    } else {
                        part1.ranges[condition.variable].1 = amount;
                        part2.ranges[condition.variable].0 = amount + 1;
                        part2.start_label = rule.destination;
                    }
                    queue.push(part1);
                    queue.push(part2);
                    break;
                }

                let whole_range_matches = if condition.is_less {
                    end_range < amount
                } else {
                    start_range > amount
                };
                if whole_range_matches {
                    queue.push(PartRange {
                        start_label: rule.destination,
                        ..part_range
                    });
                    break;
                }
            }
        }

        sum
    }
}

struct Workflow<'a> {
    label: &'a str,
    rules: std::ops::Range<usize>,
}

impl<'a> Workflow<'a> {
    fn parse(input: &'a str, rules: &mut Vec<Rule<'a>>) -> Self {
        let mut split = input.split('{');

        let label = split.next().expect("workflow has a label");
        let start = rules.len();
        rules.extend(
            split
                .next()
                .expect("workflow has a rule list in braces")
                .trim_end_matches('}')
                .split(',')
                .map(Rule::parse),
        );

        Self {
            label,
            rules: start..rules.len(),
        }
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
        assert_eq!(part1(TEST_INPUT_2), 480_738);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 167_409_079_868_000);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 131_550_418_841_958);
    }
}
