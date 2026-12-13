const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const ITEM_NUMBER: i128 = 2026;
/// Stands in for an unbounded end; instructions shift values by far less than this.
const UNBOUNDED: i128 = 1 << 100;

#[derive(Clone, Copy)]
struct Span {
    low: i128,
    high: i128,
}

impl Span {
    const EVERYTHING: Self = Self {
        low: -UNBOUNDED,
        high: UNBOUNDED,
    };

    fn point(value: i128) -> Self {
        Self {
            low: value,
            high: value,
        }
    }

    fn at_most(high: i128) -> Self {
        Self {
            low: -UNBOUNDED,
            high,
        }
    }

    fn at_least(low: i128) -> Self {
        Self {
            low,
            high: UNBOUNDED,
        }
    }

    fn intersect(self, other: Self) -> Option<Self> {
        let span = Self {
            low: self.low.max(other.low),
            high: self.high.min(other.high),
        };
        (span.low <= span.high).then_some(span)
    }

    fn contains(self, value: i128) -> bool {
        (self.low..=self.high).contains(&value)
    }
}

struct Reach {
    span: Span,
    inputs: u64,
}

impl Reach {
    fn edges(&self) -> [Edge; 2] {
        let inputs = i128::from(self.inputs);
        [
            Edge {
                at: self.span.low,
                change: inputs,
            },
            Edge {
                at: self.span.high + 1,
                change: -inputs,
            },
        ]
    }
}

#[derive(Clone, Copy)]
struct Edge {
    at: i128,
    change: i128,
}

enum Operation {
    Add(i128),
    SubtractFrom(i128),
}

impl Operation {
    fn parse(text: &str) -> Self {
        if let Some(amount) = text.strip_prefix("acc + ") {
            Self::Add(Instruction::number(amount))
        } else if let Some(amount) = text.strip_suffix(" - acc") {
            Self::SubtractFrom(Instruction::number(amount))
        } else {
            panic!("unknown operation {text:?}")
        }
    }

    fn map(&self, span: Span) -> Span {
        match *self {
            Self::Add(amount) => Span {
                low: span.low + amount,
                high: span.high + amount,
            },
            Self::SubtractFrom(amount) => Span {
                low: amount - span.high,
                high: amount - span.low,
            },
        }
    }
}

enum Condition {
    Always,
    Below(i128),
    Above(i128),
}

impl Condition {
    fn parse(text: Option<&str>) -> Self {
        let Some(text) = text else {
            return Self::Always;
        };
        if let Some(limit) = text.strip_prefix("< ") {
            Self::Below(Instruction::number(limit))
        } else if let Some(limit) = text.strip_prefix("> ") {
            Self::Above(Instruction::number(limit))
        } else {
            panic!("unknown condition {text:?}")
        }
    }

    fn split(&self, span: Span) -> [Option<Span>; 2] {
        match *self {
            Self::Always => [Some(span), None],
            Self::Below(limit) => [
                span.intersect(Span::at_most(limit - 1)),
                span.intersect(Span::at_least(limit)),
            ],
            Self::Above(limit) => [
                span.intersect(Span::at_least(limit + 1)),
                span.intersect(Span::at_most(limit)),
            ],
        }
    }
}

struct Instruction {
    operation: Operation,
    condition: Condition,
}

impl Instruction {
    fn number(text: &str) -> i128 {
        text.parse()
            .unwrap_or_else(|_| panic!("bad number {text:?}"))
    }

    fn parse(line: &str) -> Self {
        let (assignment, condition) = match line.split_once(" if acc ") {
            Some((assignment, condition)) => (assignment, Some(condition)),
            None => (line, None),
        };
        let expression = assignment
            .strip_prefix("acc = ")
            .unwrap_or_else(|| panic!("instruction {line:?} does not assign acc"));
        Self {
            operation: Operation::parse(expression),
            condition: Condition::parse(condition),
        }
    }
}

#[derive(Default)]
struct Edges {
    taken: Vec<Edge>,
    kept: Vec<Edge>,
    merged: Vec<Edge>,
}

impl Edges {
    /// Both halves come out ascending when `reached` is ascending, so `merge` needs no sort.
    fn split(&mut self, instruction: &Instruction, reached: &[Reach]) {
        self.taken.clear();
        self.kept.clear();
        for &Reach { span, inputs } in reached {
            let [taken, kept] = instruction.condition.split(span);
            if let Some(span) = taken {
                let span = instruction.operation.map(span);
                self.taken.extend(Reach { span, inputs }.edges());
            }
            if let Some(span) = kept {
                self.kept.extend(Reach { span, inputs }.edges());
            }
        }
        if let Operation::SubtractFrom(_) = instruction.operation {
            self.taken.reverse();
            // Reversing also put each span's end before its start.
            for span_edges in self.taken.as_chunks_mut::<2>().0 {
                span_edges.swap(0, 1);
            }
        }
    }

    fn merge(&mut self) -> &[Edge] {
        self.merged.clear();
        let (mut taken, mut kept) = (self.taken.as_slice(), self.kept.as_slice());
        while let ([first_taken, rest_taken @ ..], [first_kept, rest_kept @ ..]) = (taken, kept) {
            if first_kept.at < first_taken.at {
                self.merged.push(*first_kept);
                kept = rest_kept;
            } else {
                self.merged.push(*first_taken);
                taken = rest_taken;
            }
        }
        self.merged.extend_from_slice(taken);
        self.merged.extend_from_slice(kept);
        &self.merged
    }
}

struct Program(Vec<Instruction>);

impl Program {
    fn parse(input: &str) -> Self {
        Self(input.lines().map(Instruction::parse).collect())
    }

    fn single_location(&self, item: i128) -> i128 {
        match self.reach(Span::point(item))[..] {
            [Reach { span, .. }] if span.low == span.high => span.low,
            _ => panic!("the program must map one item to one location"),
        }
    }

    fn reach(&self, start: Span) -> Vec<Reach> {
        let mut reached = vec![Reach {
            span: start,
            inputs: 1,
        }];
        let mut edges = Edges::default();
        for instruction in &self.0 {
            edges.split(instruction, &reached);
            reached.clear();
            let mut inputs = 0;
            for [edge, next] in edges.merge().array_windows() {
                inputs += edge.change;
                if inputs > 0 && edge.at < next.at {
                    reached.push(Reach {
                        span: Span {
                            low: edge.at,
                            high: next.at - 1,
                        },
                        inputs: u64::try_from(inputs).expect("input count fits in u64"),
                    });
                }
            }
        }
        reached
    }
}

fn part1(input: &str) -> i128 {
    Program::parse(input).single_location(ITEM_NUMBER)
}

fn part2(input: &str) -> u64 {
    Program::parse(input)
        .reach(Span::EVERYTHING)
        .into_iter()
        .find(|reach| reach.span.contains(ITEM_NUMBER))
        .map_or(0, |reach| reach.inputs)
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
        assert_eq!(part1(TEST_INPUT_1), 3545);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 26_325_365);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 40);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 151_371_638_198_060);
    }
}
