use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const MAX_ROWS: usize = 16;
const NO_SOLUTION: u32 = u32::MAX;

struct Machine {
    lights: u64,
    buttons: Vec<Vec<usize>>,
    joltages: Vec<u16>,
}

impl Machine {
    fn parse(line: &str) -> Self {
        let mut tokens = line.split_whitespace();
        let diagram = tokens
            .next()
            .expect("every line starts with a light diagram")
            .trim_matches(['[', ']']);
        let lights = diagram
            .bytes()
            .enumerate()
            .filter(|&(_, tile)| tile == b'#')
            .fold(0, |lights, (row, _)| lights | 1u64 << row);
        let mut buttons = Vec::new();
        let mut joltages = Vec::new();
        for token in tokens {
            let inner = token.trim_matches(['(', ')', '{', '}']);
            if token.starts_with('(') {
                buttons.push(
                    inner
                        .split(',')
                        .map(|n| n.parse().expect("button indices are integers"))
                        .collect(),
                );
            } else {
                joltages = inner
                    .split(',')
                    .map(|n| n.parse().expect("joltages are integers"))
                    .collect();
            }
        }
        assert!(
            diagram.len() <= MAX_ROWS && joltages.len() <= MAX_ROWS,
            "{} lights and {} joltages exceed {MAX_ROWS} rows",
            diagram.len(),
            joltages.len()
        );
        assert!(
            buttons.len() <= 64,
            "{} buttons exceed the 64-bit press mask",
            buttons.len()
        );
        Self {
            lights,
            buttons,
            joltages,
        }
    }

    fn parse_all(input: &str) -> impl Iterator<Item = Self> {
        input.lines().map(Self::parse)
    }

    fn rows(&self) -> usize {
        self.joltages.len()
    }
}

struct Gf2Solver {
    transform: Vec<u64>,
    pivots: Vec<Option<usize>>,
    kernel_basis: Vec<u64>,
}

impl Gf2Solver {
    fn new(buttons: &[Vec<usize>], rows: usize) -> Self {
        let mut reduced = vec![0u64; rows];
        for (button, indices) in buttons.iter().enumerate() {
            for &row in indices {
                reduced[row] |= 1 << button;
            }
        }
        let mut transform: Vec<u64> = (0..rows).map(|row| 1 << row).collect();
        let mut pivots = vec![None; rows];
        let mut next_row = 0;
        for column in 0..buttons.len() {
            let Some(found) = (next_row..rows).find(|&row| reduced[row] >> column & 1 == 1) else {
                continue;
            };
            reduced.swap(next_row, found);
            transform.swap(next_row, found);
            for row in 0..rows {
                if row != next_row && reduced[row] >> column & 1 == 1 {
                    reduced[row] ^= reduced[next_row];
                    transform[row] ^= transform[next_row];
                }
            }
            pivots[next_row] = Some(column);
            next_row += 1;
        }
        let mut kernel_basis = Vec::new();
        for free in (0..buttons.len()).filter(|&column| !pivots.contains(&Some(column))) {
            let mut vector = 1u64 << free;
            for (row, pivot) in pivots.iter().enumerate() {
                if let Some(pivot) = pivot
                    && reduced[row] >> free & 1 == 1
                {
                    vector |= 1 << pivot;
                }
            }
            kernel_basis.push(vector);
        }
        Self {
            transform,
            pivots,
            kernel_basis,
        }
    }

    fn particular_solution(&self, parity: u64) -> Option<u64> {
        let mut solution = 0u64;
        for (&transform, pivot) in self.transform.iter().zip(&self.pivots) {
            let needed = (transform & parity).count_ones() % 2 == 1;
            match pivot {
                Some(pivot) => solution |= u64::from(needed) << pivot,
                None if needed => return None,
                None => {}
            }
        }
        Some(solution)
    }

    fn solutions(&self, parity: u64) -> impl Iterator<Item = u64> {
        let particular = self.particular_solution(parity);
        let basis = &self.kernel_basis;
        let count = if particular.is_some() {
            1u64 << basis.len()
        } else {
            0
        };
        let mut current = particular.unwrap_or(0);
        (0..count).map(move |step| {
            if step > 0 {
                current ^= basis[step.trailing_zeros() as usize];
            }
            current
        })
    }
}

#[derive(Default)]
struct FxHasher(u64);

impl Hasher for FxHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for chunk in bytes.chunks(8) {
            let mut word = [0u8; 8];
            word[..chunk.len()].copy_from_slice(chunk);
            self.0 = (self.0.rotate_left(5) ^ u64::from_le_bytes(word))
                .wrapping_mul(0x517c_c1b7_2722_0a95);
        }
    }
}

type Joltages = [u16; MAX_ROWS];

struct JoltageSearch<'a> {
    buttons: &'a [Vec<usize>],
    solver: Gf2Solver,
    memo: HashMap<Joltages, u32, BuildHasherDefault<FxHasher>>,
}

impl<'a> JoltageSearch<'a> {
    fn new(machine: &'a Machine) -> Self {
        Self {
            buttons: &machine.buttons,
            solver: Gf2Solver::new(&machine.buttons, machine.rows()),
            memo: HashMap::default(),
        }
    }

    fn parity(joltages: &Joltages) -> u64 {
        joltages
            .iter()
            .enumerate()
            .fold(0, |parity, (row, &joltage)| {
                parity | u64::from(joltage & 1) << row
            })
    }

    fn halved_remainder(&self, presses: u64, joltages: &Joltages) -> Option<Joltages> {
        let mut remaining = *joltages;
        let mut bits = presses;
        while bits != 0 {
            for &row in &self.buttons[bits.trailing_zeros() as usize] {
                remaining[row] = remaining[row].checked_sub(1)?;
            }
            bits &= bits - 1;
        }
        for joltage in &mut remaining {
            assert_eq!(
                *joltage % 2,
                0,
                "joltage {joltage} is even after matching the parity"
            );
            *joltage /= 2;
        }
        Some(remaining)
    }

    fn fewest_presses(&mut self, joltages: &Joltages) -> u32 {
        if joltages.iter().all(|&joltage| joltage == 0) {
            return 0;
        }
        if let Some(&cached) = self.memo.get(joltages) {
            return cached;
        }
        let candidates: Vec<u64> = self.solver.solutions(Self::parity(joltages)).collect();
        let mut best = NO_SOLUTION;
        for presses in candidates {
            let Some(halved) = self.halved_remainder(presses, joltages) else {
                continue;
            };
            let rest = self.fewest_presses(&halved);
            if rest != NO_SOLUTION {
                best = best.min(presses.count_ones() + 2 * rest);
            }
        }
        self.memo.insert(*joltages, best);
        best
    }
}

impl Machine {
    fn fewest_light_presses(&self) -> u32 {
        Gf2Solver::new(&self.buttons, self.rows())
            .solutions(self.lights)
            .map(u64::count_ones)
            .min()
            .expect("the light equations have at least one solution")
    }

    fn fewest_joltage_presses(&self) -> u32 {
        let mut target = [0u16; MAX_ROWS];
        target[..self.rows()].copy_from_slice(&self.joltages);
        JoltageSearch::new(self).fewest_presses(&target)
    }
}

fn part1(input: &str) -> i32 {
    Machine::parse_all(input)
        .map(|machine| {
            i32::try_from(machine.fewest_light_presses()).expect("press count fits in i32")
        })
        .sum()
}

fn part2(input: &str) -> i32 {
    Machine::parse_all(input)
        .map(|machine| {
            i32::try_from(machine.fewest_joltage_presses()).expect("press count fits in i32")
        })
        .sum()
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
        assert_eq!(part1(TEST_INPUT_1), 7);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 545);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 33);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 22430);
    }
}
