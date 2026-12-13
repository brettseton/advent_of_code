const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const PART1_EXPANSION: usize = 2;
const PART2_EXPANSION: usize = 1_000_000;

struct Point {
    x: usize,
    y: usize,
}

struct GalaxyMap {
    galaxies: Vec<Point>,
    expanded_rows: Vec<usize>,
    expanded_cols: Vec<usize>,
}

impl GalaxyMap {
    fn parse(input: &str) -> Self {
        let map_width = input.lines().nth(0).unwrap_or("").len();
        let map_height = input.lines().count();
        let map: Vec<char> = input.lines().flat_map(|x| x.chars()).collect();

        let galaxies: Vec<Point> = map
            .iter()
            .enumerate()
            .filter(|&(_, &ch)| ch == '#')
            .map(|(i, _)| Point {
                x: i % map_width,
                y: i / map_width,
            })
            .collect();

        let expanded_rows: Vec<usize> = map
            .chunks(map_width)
            .enumerate()
            .filter_map(|(row_index, row)| row.iter().all(|&x| x == '.').then_some(row_index))
            .collect();

        let expanded_cols: Vec<usize> = (0..map_width)
            .filter(|&x| (0..map_height).all(|y| map[x + y * map_width] == '.'))
            .collect();

        Self {
            galaxies,
            expanded_rows,
            expanded_cols,
        }
    }

    fn distance_sum_after_expansion(&self, expansion_size: usize) -> usize {
        self.galaxies
            .iter()
            .enumerate()
            .flat_map(|(i, galaxy1)| {
                self.galaxies.iter().skip(i + 1).map(|galaxy2| {
                    let max_x = galaxy1.x.max(galaxy2.x);
                    let min_x = galaxy1.x.min(galaxy2.x);
                    let max_y = galaxy1.y.max(galaxy2.y);
                    let min_y = galaxy1.y.min(galaxy2.y);

                    let expanded_col_count = self
                        .expanded_cols
                        .iter()
                        .filter(|&&x| x > min_x && x < max_x)
                        .count();
                    let expanded_row_count = self
                        .expanded_rows
                        .iter()
                        .filter(|&&y| y > min_y && y < max_y)
                        .count();

                    (max_x - min_x + max_y - min_y)
                        + expanded_col_count * (expansion_size - 1)
                        + expanded_row_count * (expansion_size - 1)
                })
            })
            .sum()
    }
}

fn part1(input: &str) -> usize {
    GalaxyMap::parse(input).distance_sum_after_expansion(PART1_EXPANSION)
}

fn part2(input: &str) -> usize {
    GalaxyMap::parse(input).distance_sum_after_expansion(PART2_EXPANSION)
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
        assert_eq!(part1(TEST_INPUT_1), 374);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 9_742_154);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 82_000_210);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 411_142_919_886);
    }
}
