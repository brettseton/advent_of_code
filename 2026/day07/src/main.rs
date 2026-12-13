use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::ops::{Add, Div, Mul, Neg, Sub};

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const PART1_TARGET: &str = "SHOVEL";
const PART2_TARGET: &str = "X";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Point {
    x: i64,
    y: i64,
}

impl Point {
    fn parse(text: &str) -> Self {
        let (x, y) = text
            .split_once(',')
            .unwrap_or_else(|| panic!("bad coordinates {text}"));
        let number = |n: &str| {
            n.parse()
                .unwrap_or_else(|_| panic!("bad coordinate {n} in {text}"))
        };
        Self {
            x: number(x),
            y: number(y),
        }
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Ratio {
    num: i64,
    den: i64,
}

impl Ratio {
    const ZERO: Self = Self { num: 0, den: 1 };
    const ONE: Self = Self { num: 1, den: 1 };

    fn new(num: i64, den: i64) -> Self {
        assert_ne!(den, 0, "division by zero");
        if den == 1 {
            return Self { num, den };
        }
        let divisor = Self::gcd(num.abs(), den.abs()) * den.signum();
        Self {
            num: num / divisor,
            den: den / divisor,
        }
    }

    fn gcd(a: i64, b: i64) -> i64 {
        if b == 0 {
            a
        } else {
            Self::gcd(b, a % b)
        }
    }

    fn product(a: i64, b: i64) -> i64 {
        a.checked_mul(b).expect("coordinates overflow i64")
    }

    fn whole(self) -> Option<i64> {
        (self.den == 1).then_some(self.num)
    }
}

impl From<i64> for Ratio {
    fn from(n: i64) -> Self {
        Self { num: n, den: 1 }
    }
}

impl Add for Ratio {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        let num = Self::product(self.num, other.den)
            .checked_add(Self::product(other.num, self.den))
            .expect("coordinates overflow i64");
        Self::new(num, Self::product(self.den, other.den))
    }
}

impl Sub for Ratio {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        self + -other
    }
}

impl Neg for Ratio {
    type Output = Self;
    fn neg(self) -> Self {
        Self {
            num: -self.num,
            den: self.den,
        }
    }
}

impl Mul for Ratio {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        Self::new(
            Self::product(self.num, other.num),
            Self::product(self.den, other.den),
        )
    }
}

impl Div for Ratio {
    type Output = Self;
    fn div(self, other: Self) -> Self {
        Self::new(
            Self::product(self.num, other.den),
            Self::product(self.den, other.num),
        )
    }
}

#[derive(Clone, Debug)]
struct Linear {
    terms: BTreeMap<usize, Ratio>,
    constant: [Ratio; 2],
}

impl Linear {
    fn name(id: usize) -> Self {
        Self {
            terms: BTreeMap::from([(id, Ratio::ONE)]),
            constant: [Ratio::ZERO; 2],
        }
    }

    fn coefficient(&self, id: usize) -> Ratio {
        self.terms.get(&id).copied().unwrap_or(Ratio::ZERO)
    }

    fn add_scaled(&mut self, other: &Self, factor: Ratio) {
        for (&id, &coefficient) in &other.terms {
            let sum = self.coefficient(id) + coefficient * factor;
            if sum == Ratio::ZERO {
                self.terms.remove(&id);
            } else {
                self.terms.insert(id, sum);
            }
        }
        for (mine, theirs) in self.constant.iter_mut().zip(other.constant) {
            *mine = *mine + theirs * factor;
        }
    }

    fn substitute(&mut self, id: usize, value: &Self) {
        if let Some(coefficient) = self.terms.remove(&id) {
            self.add_scaled(value, coefficient);
        }
    }
}

struct LinearSystem {
    solved: Vec<Option<Linear>>,
    used_by: Vec<Vec<usize>>,
}

impl LinearSystem {
    fn new(names: usize) -> Self {
        Self {
            solved: vec![None; names],
            used_by: vec![Vec::new(); names],
        }
    }

    fn expand(&self, id: usize) -> Cow<'_, Linear> {
        self.solved[id]
            .as_ref()
            .map_or_else(|| Cow::Owned(Linear::name(id)), Cow::Borrowed)
    }

    fn add(&mut self, terms: &[(usize, i64)], rhs: Point) {
        let mut residual = Linear {
            terms: BTreeMap::new(),
            constant: [-Ratio::from(rhs.x), -Ratio::from(rhs.y)],
        };
        for &(id, coefficient) in terms {
            residual.add_scaled(&self.expand(id), Ratio::from(coefficient));
        }
        let Some((pivot, coefficient)) = residual.terms.pop_first() else {
            assert_eq!(
                residual.constant,
                [Ratio::ZERO; 2],
                "contradictory instructions"
            );
            return;
        };
        let mut value = Linear {
            terms: BTreeMap::new(),
            constant: [Ratio::ZERO; 2],
        };
        value.add_scaled(&residual, -Ratio::ONE / coefficient);
        for user in std::mem::take(&mut self.used_by[pivot]) {
            self.solved[user]
                .as_mut()
                .expect("only solved names use others")
                .substitute(pivot, &value);
            for &term in value.terms.keys() {
                self.used_by[term].push(user);
            }
        }
        for &term in value.terms.keys() {
            self.used_by[term].push(pivot);
        }
        self.solved[pivot] = Some(value);
    }

    fn value(&self, id: usize) -> Option<Point> {
        let expression = self.solved[id].as_ref().filter(|e| e.terms.is_empty())?;
        let [x, y] = expression
            .constant
            .map(|c| c.whole().expect("whole coordinates"));
        Some(Point { x, y })
    }
}

#[derive(Clone, Copy)]
enum Rule {
    At(Point),
    Offset { from: usize, by: Point },
    Between(usize, usize),
}

impl Rule {
    fn equation(self, target: usize) -> (Vec<(usize, i64)>, Point) {
        match self {
            Self::At(point) => (vec![(target, 1)], point),
            Self::Offset { from, by } => (vec![(target, 1), (from, -1)], by),
            Self::Between(a, b) => (vec![(target, 2), (a, -1), (b, -1)], Point { x: 0, y: 0 }),
        }
    }
}

struct Survey<'a> {
    ids: HashMap<&'a str, usize>,
    rules: Vec<(usize, Rule)>,
}

impl<'a> Survey<'a> {
    fn parse(input: &'a str) -> Self {
        let mut survey = Self {
            ids: HashMap::new(),
            rules: Vec::new(),
        };
        for line in input.lines() {
            let (name, definition) = line
                .split_once(" is ")
                .unwrap_or_else(|| panic!("bad line {line}"));
            let rule = if let Some(point) = definition.strip_prefix("at ") {
                Rule::At(Point::parse(point))
            } else if let Some(pair) = definition.strip_prefix("between ") {
                let (a, b) = pair
                    .split_once(" and ")
                    .unwrap_or_else(|| panic!("bad line {line}"));
                Rule::Between(survey.id(a), survey.id(b))
            } else if let Some((by, from)) = definition.split_once(" from ") {
                Rule::Offset {
                    from: survey.id(from),
                    by: Point::parse(by),
                }
            } else {
                panic!("bad line {line}");
            };
            let target = survey.id(name);
            survey.rules.push((target, rule));
        }
        survey
    }

    fn id(&mut self, name: &'a str) -> usize {
        let next = self.ids.len();
        *self.ids.entry(name).or_insert(next)
    }

    fn locate(&self, name: &str) -> Point {
        let id = *self
            .ids
            .get(name)
            .unwrap_or_else(|| panic!("{name} is never mentioned"));
        let mut system = LinearSystem::new(self.ids.len());
        for &(target, rule) in &self.rules {
            let (terms, rhs) = rule.equation(target);
            system.add(&terms, rhs);
        }
        system
            .value(id)
            .unwrap_or_else(|| panic!("the instructions do not pin down {name}"))
    }
}

fn part1(input: &str) -> String {
    Survey::parse(input).locate(PART1_TARGET).to_string()
}

fn part2(input: &str) -> String {
    Survey::parse(input).locate(PART2_TARGET).to_string()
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
        assert_eq!(part1(TEST_INPUT_1), "10185,13797");
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), "13317,17582");
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), "12080,15922");
    }
}
