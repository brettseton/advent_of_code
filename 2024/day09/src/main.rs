use std::{cmp::Reverse, collections::BinaryHeap};

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const MAX_RUN: usize = 9;

#[derive(Debug, Clone, Copy)]
struct Extent {
    start: usize,
    length: usize,
}

impl Extent {
    fn checksum(&self, file_id: usize) -> usize {
        file_id * (self.length * self.start + self.length * (self.length - 1) / 2)
    }
}

struct DiskMap {
    files: Vec<Extent>,
    gaps: Vec<Extent>,
}

impl DiskMap {
    fn parse(input: &str) -> Self {
        let mut files = Vec::new();
        let mut gaps = Vec::new();
        let mut start = 0;
        for (index, byte) in input.trim().bytes().enumerate() {
            assert!(
                byte.is_ascii_digit(),
                "disk map byte {index} is a digit, got {:?}",
                char::from(byte)
            );
            let extent = Extent {
                start,
                length: (byte - b'0') as usize,
            };
            start += extent.length;
            if index % 2 == 0 {
                files.push(extent);
            } else {
                gaps.push(extent);
            }
        }
        Self { files, gaps }
    }

    fn fragmenting_checksum(&self) -> usize {
        let file_blocks: usize = self.files.iter().map(|file| file.length).sum();
        let end = self.files.last().map_or(0, |file| file.start + file.length);
        let mut slots = vec![usize::MAX; end];
        for (file_id, file) in self.files.iter().enumerate() {
            slots[file.start..file.start + file.length].fill(file_id);
        }
        let mut right = end;
        let mut checksum = 0;
        for left in 0..file_blocks {
            if slots[left] == usize::MAX {
                right -= 1;
                while slots[right] == usize::MAX {
                    right -= 1;
                }
                slots[left] = slots[right];
            }
            checksum += left * slots[left];
        }
        checksum
    }

    fn whole_file_checksum(&self) -> usize {
        let mut free_starts: [BinaryHeap<Reverse<usize>>; MAX_RUN + 1] = Default::default();
        for gap in &self.gaps {
            if gap.length > 0 {
                free_starts[gap.length].push(Reverse(gap.start));
            }
        }
        let mut checksum = 0;
        for (file_id, file) in self.files.iter().enumerate().rev() {
            let best = (file.length..=MAX_RUN)
                .filter_map(|length| {
                    free_starts[length]
                        .peek()
                        .map(|&Reverse(start)| (start, length))
                })
                .filter(|&(start, _)| start < file.start)
                .min();
            let placed = match best {
                Some((start, length)) => {
                    free_starts[length].pop();
                    if length > file.length {
                        free_starts[length - file.length].push(Reverse(start + file.length));
                    }
                    Extent {
                        start,
                        length: file.length,
                    }
                }
                None => *file,
            };
            checksum += placed.checksum(file_id);
        }
        checksum
    }
}

fn part1(input: &str) -> usize {
    DiskMap::parse(input).fragmenting_checksum()
}

fn part2(input: &str) -> usize {
    DiskMap::parse(input).whole_file_checksum()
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
        assert_eq!(part1(TEST_INPUT_1), 1928);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 6_432_869_891_895);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 2858);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 6_467_290_479_134);
    }
}
