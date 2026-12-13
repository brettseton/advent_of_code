const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

#[derive(Clone)]
struct Lens {
    label: String,
    focal_length: usize,
}

struct Sequence(Vec<String>);

impl Sequence {
    fn parse(input: &str) -> Self {
        Self(input.split(',').map(String::from).collect())
    }

    fn hash_sum(&self) -> usize {
        self.0.iter().map(|calc| Self::hash(calc)).sum()
    }

    fn box_score(&self) -> usize {
        let mut boxes: Vec<Vec<Lens>> = vec![vec![]; 256];
        for calc in self.0.iter() {
            if calc.contains('-') {
                if let Some((label, _operation)) = calc.split_once('-') {
                    let hash = Self::hash(label);

                    match boxes[hash]
                        .iter()
                        .enumerate()
                        .find(|(_i, x)| x.label == label)
                    {
                        Some((index, _)) => {
                            boxes[hash].remove(index);
                        }
                        None => continue,
                    }
                }
            } else if let Some((label, focal_length_str)) = calc.split_once('=') {
                let hash = Self::hash(label);
                let lens = Lens {
                    label: label.to_string(),
                    focal_length: focal_length_str.parse::<usize>().unwrap(),
                };
                match boxes[hash]
                    .iter()
                    .enumerate()
                    .find(|(_i, x)| x.label == label)
                {
                    Some((index, _)) => {
                        boxes[hash][index].focal_length = lens.focal_length;
                    }
                    None => {
                        boxes[hash].push(lens);
                    }
                }
            }
        }

        boxes
            .iter()
            .enumerate()
            .map(|(box_id, x)| {
                x.iter()
                    .enumerate()
                    .map(|(slot_id, lens)| (box_id + 1) * (slot_id + 1) * lens.focal_length)
                    .sum::<usize>()
            })
            .sum()
    }

    fn hash(s: &str) -> usize {
        let mut sum = 0;

        for c in s.chars() {
            sum = (sum + c as usize) * 17 % 256;
        }

        sum
    }
}

fn part1(input: &str) -> usize {
    Sequence::parse(input).hash_sum()
}

fn part2(input: &str) -> usize {
    Sequence::parse(input).box_score()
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
        assert_eq!(part1(TEST_INPUT_1), 1320);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 512283);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 145);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 215827);
    }
}
