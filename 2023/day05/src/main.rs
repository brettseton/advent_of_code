const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

struct SeedRange {
    start: usize,
    range: usize,
}

struct SourceToDestination {
    destination_start: usize,
    source_start: usize,
    range_length: usize,
}

impl SourceToDestination {
    fn parse(line: &str) -> Self {
        let values: Vec<usize> = line
            .split_whitespace()
            .map(|x| x.parse().expect("Unable to parse ranges"))
            .collect();
        let [destination_start, source_start, range_length] = values[..] else {
            panic!("Expected three numbers in {line:?}");
        };
        Self {
            destination_start,
            source_start,
            range_length,
        }
    }
}

struct Map {
    source_to_destinations: Vec<SourceToDestination>,
}

impl Map {
    fn parse(section: &str) -> Self {
        Self {
            source_to_destinations: section
                .lines()
                .skip(1)
                .map(SourceToDestination::parse)
                .collect(),
        }
    }

    fn destination(&self, start: usize) -> usize {
        for source_to_destination in self.source_to_destinations.iter() {
            if start >= source_to_destination.source_start
                && start <= source_to_destination.source_start + source_to_destination.range_length
            {
                return start - source_to_destination.source_start
                    + source_to_destination.destination_start;
            }
        }

        start
    }

    fn destination_ranges(&self, seed_ranges: Vec<SeedRange>) -> Vec<SeedRange> {
        let mut all_destination_ranges = Vec::new();
        for seed_range in seed_ranges {
            let mut destination_ranges = Vec::new();
            for source_to_destination in self.source_to_destinations.iter() {
                let start = source_to_destination.source_start;
                let end =
                    source_to_destination.source_start + source_to_destination.range_length - 1;

                let seed_start = seed_range.start;
                let seed_end = seed_range.start + seed_range.range - 1;
                if seed_end >= start && seed_start <= end {
                    if seed_start >= start && seed_end <= end {
                        let new_start =
                            seed_start - start + source_to_destination.destination_start;
                        let new_range = seed_range.range;
                        destination_ranges.push(SeedRange {
                            start: new_start,
                            range: new_range,
                        });
                        break;
                    } else if seed_start >= start && seed_end > end {
                        let new_start =
                            seed_start - start + source_to_destination.destination_start;
                        let new_range = end - seed_start + 1;

                        destination_ranges.push(SeedRange {
                            start: new_start,
                            range: new_range,
                        });
                        let split_start = end + 1;
                        let split_range = seed_end - end;

                        let mut remaining_destinations = self.destination_ranges(vec![SeedRange {
                            start: split_start,
                            range: split_range,
                        }]);

                        destination_ranges.append(&mut remaining_destinations);
                        break;
                    } else if seed_start < start && seed_end <= end {
                        let split_start = seed_start;
                        let split_range = start - seed_start;

                        let mut remaining_destinations = self.destination_ranges(vec![SeedRange {
                            start: split_start,
                            range: split_range,
                        }]);
                        destination_ranges.append(&mut remaining_destinations);
                        let new_start = source_to_destination.destination_start;
                        let new_range = seed_end - start + 1;

                        destination_ranges.push(SeedRange {
                            start: new_start,
                            range: new_range,
                        });

                        break;
                    } else if seed_start < start && seed_end > end {
                        let split_start = seed_start;
                        let split_range = start - seed_start;

                        let mut remaining_destinations = self.destination_ranges(vec![SeedRange {
                            start: split_start,
                            range: split_range,
                        }]);
                        destination_ranges.append(&mut remaining_destinations);
                        let new_start = source_to_destination.destination_start;
                        let new_range = end - start + 1;

                        destination_ranges.push(SeedRange {
                            start: new_start,
                            range: new_range,
                        });
                        let split_start = end + 1;
                        let split_range = seed_end - end;

                        let mut remaining_destinations = self.destination_ranges(vec![SeedRange {
                            start: split_start,
                            range: split_range,
                        }]);
                        destination_ranges.append(&mut remaining_destinations);

                        break;
                    }
                }
            }
            if destination_ranges.is_empty() {
                destination_ranges.push(SeedRange {
                    start: seed_range.start,
                    range: seed_range.range,
                });
            }
            all_destination_ranges.append(&mut destination_ranges);
        }
        all_destination_ranges
    }
}

struct Almanac {
    seeds: Vec<usize>,
    maps: Vec<Map>,
}

impl Almanac {
    fn parse(input: &str) -> Self {
        let mut sections = input.split("\n\n");
        let seeds = sections
            .next()
            .expect("some seeds")
            .split(':')
            .nth(1)
            .expect("some seeds")
            .split_whitespace()
            .map(|x| x.parse().expect("Unable to parse seeds"))
            .collect();
        Self {
            seeds,
            maps: sections.map(Map::parse).collect(),
        }
    }

    fn lowest_seed_location(&self) -> usize {
        self.seeds
            .iter()
            .map(|&seed| {
                self.maps
                    .iter()
                    .fold(seed, |value, map| map.destination(value))
            })
            .min()
            .expect("there will be a map")
    }

    fn lowest_seed_range_location(&self) -> usize {
        let mut lowest: Option<usize> = None;
        for chunks in self.seeds.chunks(2) {
            let mut seed_ranges = vec![SeedRange {
                start: chunks[0],
                range: chunks[1],
            }];
            for map in self.maps.iter() {
                seed_ranges = map.destination_ranges(seed_ranges);
            }
            lowest = lowest
                .into_iter()
                .chain(seed_ranges.iter().map(|r| r.start))
                .min();
        }
        lowest.unwrap_or(0)
    }
}

fn part1(input: &str) -> usize {
    Almanac::parse(input).lowest_seed_location()
}

fn part2(input: &str) -> usize {
    Almanac::parse(input).lowest_seed_range_location()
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
        assert_eq!(part1(TEST_INPUT_1), 35);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 278755257);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 46);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 26829166);
    }
}
