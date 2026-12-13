const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const DECRYPTION_KEY: i64 = 811_589_153;

struct Mixer {
    values: Vec<i64>,
    blocks: Vec<Vec<u16>>,
    block_of: Vec<u16>,
}

impl Mixer {
    const BLOCK: usize = 256;

    fn parse(input: &str, key: i64) -> Self {
        let values: Vec<i64> = input
            .lines()
            .filter(|l| !l.is_empty())
            .map(|l| l.trim().parse::<i64>().unwrap() * key)
            .collect();
        assert!(values.len() <= usize::from(u16::MAX));
        let order: Vec<u16> = (0..values.len() as u16).collect();
        let mut mixer = Mixer {
            block_of: vec![0; values.len()],
            values,
            blocks: Vec::new(),
        };
        mixer.rebuild(order);
        mixer
    }

    fn flatten(&self) -> Vec<u16> {
        self.blocks.iter().flatten().copied().collect()
    }

    fn rebuild(&mut self, order: Vec<u16>) {
        self.blocks.clear();
        for (block, chunk) in order.chunks(Self::BLOCK).enumerate() {
            for &id in chunk {
                self.block_of[usize::from(id)] = block as u16;
            }
            self.blocks.push(chunk.to_vec());
        }
    }

    fn mix(&mut self) {
        let modulus = self.values.len() as i64 - 1;
        for id in 0..self.values.len() {
            let block = usize::from(self.block_of[id]);
            let within = self.blocks[block]
                .iter()
                .position(|&x| usize::from(x) == id)
                .unwrap();
            let before: usize = self.blocks[..block].iter().map(Vec::len).sum();
            self.blocks[block].remove(within);

            let to = (before as i64 + within as i64 + self.values[id]).rem_euclid(modulus) as usize;
            let mut start = 0;
            let mut target = self.blocks.len() - 1;
            for (index, blk) in self.blocks.iter().enumerate() {
                if to < start + blk.len() {
                    target = index;
                    break;
                }
                start += blk.len();
            }
            self.blocks[target].insert(to - start, id as u16);
            self.block_of[id] = target as u16;

            if id % Self::BLOCK == Self::BLOCK - 1 {
                let order = self.flatten();
                self.rebuild(order);
            }
        }
    }

    fn grove_coordinates(&self) -> i64 {
        let order = self.flatten();
        let n = order.len();
        let zero = order
            .iter()
            .position(|&id| self.values[usize::from(id)] == 0)
            .unwrap();
        [1000, 2000, 3000]
            .iter()
            .map(|offset| self.values[usize::from(order[(zero + offset) % n])])
            .sum()
    }

    fn solve(input: &str, key: i64, rounds: usize) -> i64 {
        let mut mixer = Mixer::parse(input, key);
        for _ in 0..rounds {
            mixer.mix();
        }
        mixer.grove_coordinates()
    }
}

fn part1(input: &str) -> i64 {
    Mixer::solve(input, 1, 1)
}

fn part2(input: &str) -> i64 {
    Mixer::solve(input, DECRYPTION_KEY, 10)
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
        assert_eq!(part1(TEST_INPUT_1), 3);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 10707);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 1623178306);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 2488332343098);
    }
}
