use std::cmp::Ordering;

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

struct Puzzle {
    rows: Vec<AshRockMap>,
}

impl Puzzle {
    fn parse(input: &str) -> Self {
        let rows = input.split("\n\n").map(AshRockMap::parse).collect();
        Self { rows }
    }

    fn mirror_location(&self) -> usize {
        self.rows.iter().map(|x| x.get_mirror_location(0)).sum()
    }

    fn mirror_location_with_smudge(&self) -> usize {
        self.rows.iter().map(|x| x.get_mirror_location(1)).sum()
    }
}

struct AshRockMap {
    map: Vec<String>,
}

impl AshRockMap {
    fn parse(input: &str) -> Self {
        Self {
            map: input.lines().map(|x| x.to_string()).collect(),
        }
    }

    fn get_mirror_location(&self, allowed_differences: usize) -> usize {
        if let Some(match_index) =
            Self::get_mirror_location_from_lines(&self.map, allowed_differences)
        {
            return match_index * 100;
        }

        let map_width = self.map.first().unwrap().len();
        let map_height = self.map.len();
        let vertical_map: Vec<String> = (0..map_width)
            .map(|x| {
                (0..map_height)
                    .map(|y| {
                        self.map
                            .get(y)
                            .unwrap_or(&"".to_string())
                            .chars()
                            .nth(x)
                            .unwrap_or(' ')
                    })
                    .collect()
            })
            .collect();

        if let Some(match_index) =
            Self::get_mirror_location_from_lines(&vertical_map, allowed_differences)
        {
            return match_index;
        }

        0
    }

    fn get_mirror_location_from_lines(
        lines: &[String],
        allowed_differences: usize,
    ) -> Option<usize> {
        let mut prev = lines.first().unwrap();

        for (index, line) in lines.iter().enumerate().skip(1) {
            let mut acc_differences = 0;

            let num_differences = Self::get_differences(line, prev);

            match num_differences.cmp(&allowed_differences) {
                Ordering::Greater => {
                    prev = line;
                    continue;
                }
                Ordering::Less => (),
                Ordering::Equal => {
                    acc_differences = num_differences;
                }
            }

            for i in 1..lines.len() {
                if i > index - 1 {
                    if acc_differences != allowed_differences {
                        break;
                    }
                    return Some(index);
                }
                if let Some(check_up) = lines.get(index - i - 1) {
                    if let Some(check_down) = lines.get(index + i) {
                        let num_differences = Self::get_differences(check_up, check_down);

                        if num_differences + acc_differences <= allowed_differences {
                            acc_differences += num_differences;
                            continue;
                        } else {
                            break;
                        }
                    } else {
                        if acc_differences != allowed_differences {
                            break;
                        }
                        return Some(index);
                    }
                } else {
                    if acc_differences != allowed_differences {
                        break;
                    }
                    return Some(index);
                }
            }

            prev = line;
        }

        None
    }

    fn get_differences(str1: &str, str2: &str) -> usize {
        str1.chars()
            .zip(str2.chars())
            .filter(|&(c1, c2)| c1 != c2)
            .count()
    }
}

fn part1(input: &str) -> usize {
    Puzzle::parse(input).mirror_location()
}

fn part2(input: &str) -> usize {
    Puzzle::parse(input).mirror_location_with_smudge()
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
        assert_eq!(part1(TEST_INPUT_1), 405);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 35691);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 400);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 39037);
    }
}
