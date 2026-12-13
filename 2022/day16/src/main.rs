use std::collections::HashMap;

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const INFINITY: i32 = 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct ValveId(usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct ValveMask(u32);

impl ValveMask {
    fn new() -> Self {
        Self(0)
    }

    fn set(self, id: ValveId) -> Self {
        Self(self.0 | (1 << id.0))
    }

    fn is_set(self, id: ValveId) -> bool {
        (self.0 & (1 << id.0)) != 0
    }

    fn pop_lowest(&mut self) -> Option<ValveId> {
        if self.0 == 0 {
            return None;
        }
        let id = ValveId(self.0.trailing_zeros() as usize);
        self.0 &= self.0 - 1;
        Some(id)
    }

    fn as_usize(self) -> usize {
        self.0 as usize
    }

    fn complement(self, max_mask: u32) -> Self {
        Self((!self.0) & max_mask)
    }
}

struct RawValveInfo<'a> {
    name: &'a str,
    flow_rate: i32,
    neighbors: Vec<&'a str>,
}

struct ValveNode {
    flow_rate: i32,
    distances: Vec<i32>,
}

struct ValveNetwork {
    nodes: Vec<ValveNode>,
    start_id: ValveId,
    flow_node_count: usize,
    by_flow_descending: Vec<ValveId>,
}

struct NetworkBuilder<'a> {
    raw_data: Vec<RawValveInfo<'a>>,
}

impl<'a> NetworkBuilder<'a> {
    fn parse(input: &'a str) -> Self {
        let raw_data = input
            .lines()
            .filter(|line| !line.is_empty())
            .map(|line| {
                let parts: Vec<&str> = line.split_whitespace().collect();
                assert!(parts.len() >= 10, "Invalid line format: {line}");

                let name = parts[1];
                let flow_rate = parts[4]
                    .trim_start_matches("rate=")
                    .trim_end_matches(';')
                    .parse::<i32>()
                    .unwrap_or_else(|e| panic!("Invalid flow rate: {e}"));

                let neighbors = parts[9..]
                    .iter()
                    .map(|&s| s.trim_end_matches(','))
                    .collect();

                RawValveInfo {
                    name,
                    flow_rate,
                    neighbors,
                }
            })
            .collect();

        Self { raw_data }
    }

    fn build(self) -> ValveNetwork {
        let mut all_names: Vec<&str> = self.raw_data.iter().map(|v| v.name).collect();
        all_names.sort_unstable();

        let name_to_idx: HashMap<&str, usize> =
            all_names.iter().enumerate().map(|(i, &n)| (n, i)).collect();

        assert!(
            name_to_idx.contains_key("AA"),
            "Starting valve 'AA' not found"
        );

        let n = all_names.len();
        let dist_matrix = self.compute_distance_matrix(n, &name_to_idx);

        let mut flow_valves: Vec<&RawValveInfo> =
            self.raw_data.iter().filter(|v| v.flow_rate > 0).collect();
        flow_valves.sort_unstable_by_key(|v| v.name);

        let flow_node_count = flow_valves.len();

        let nodes: Vec<ValveNode> = flow_valves
            .iter()
            .map(|valve| {
                let distances =
                    Self::map_distances(valve.name, &flow_valves, &name_to_idx, &dist_matrix, n);
                ValveNode {
                    flow_rate: valve.flow_rate,
                    distances,
                }
            })
            .collect();

        let start_distances =
            Self::map_distances("AA", &flow_valves, &name_to_idx, &dist_matrix, n);

        let mut final_nodes = nodes;
        final_nodes.push(ValveNode {
            flow_rate: 0,
            distances: start_distances,
        });

        let mut by_flow_descending: Vec<ValveId> = (0..flow_node_count).map(ValveId).collect();
        by_flow_descending
            .sort_unstable_by_key(|id| std::cmp::Reverse(final_nodes[id.0].flow_rate));

        ValveNetwork {
            by_flow_descending,
            nodes: final_nodes,
            start_id: ValveId(flow_node_count),
            flow_node_count,
        }
    }

    fn compute_distance_matrix(&self, n: usize, name_to_idx: &HashMap<&str, usize>) -> Vec<i32> {
        let mut dists = vec![INFINITY; n * n];
        for i in 0..n {
            dists[i * n + i] = 0;
        }

        for valve in &self.raw_data {
            let u = name_to_idx[valve.name];
            for &neighbor in &valve.neighbors {
                if let Some(&v) = name_to_idx.get(neighbor) {
                    Self::dist_matrix_set(&mut dists, u, v, n, 1);
                }
            }
        }

        for k in 0..n {
            for i in 0..n {
                let ik = i * n + k;
                if dists[ik] >= INFINITY {
                    continue;
                }
                for j in 0..n {
                    let kj = k * n + j;
                    let ij = i * n + j;
                    dists[ij] = dists[ij].min(dists[ik] + dists[kj]);
                }
            }
        }
        dists
    }

    fn map_distances(
        source: &str,
        targets: &[&RawValveInfo],
        name_to_idx: &HashMap<&str, usize>,
        matrix: &[i32],
        n: usize,
    ) -> Vec<i32> {
        let u = name_to_idx[source];
        targets
            .iter()
            .map(|target| matrix[u * n + name_to_idx[target.name]])
            .collect()
    }

    fn dist_matrix_set(matrix: &mut [i32], u: usize, v: usize, n: usize, val: i32) {
        matrix[u * n + v] = val;
    }
}

impl ValveNetwork {
    fn parse(input: &str) -> Self {
        NetworkBuilder::parse(input).build()
    }

    fn mask_count(&self) -> usize {
        1 << self.flow_node_count
    }

    fn max_mask(&self) -> u32 {
        u32::try_from(self.mask_count() - 1).expect("flow node count keeps masks within u32")
    }

    fn iter_masks(&self) -> impl Iterator<Item = ValveMask> {
        (0..=self.max_mask()).map(ValveMask)
    }

    fn solve_for_subsets(&self, time_limit: i32) -> Vec<i32> {
        let mut max_pressures = vec![0; self.mask_count()];
        self.dfs(
            self.start_id,
            time_limit,
            ValveMask::new(),
            0,
            &mut max_pressures,
        );
        self.sos_dp(max_pressures)
    }

    fn dfs(
        &self,
        u: ValveId,
        time: i32,
        mask: ValveMask,
        pressure: i32,
        max_pressures: &mut [i32],
    ) {
        max_pressures[mask.as_usize()] = max_pressures[mask.as_usize()].max(pressure);

        let node = &self.nodes[u.0];
        let mut remaining = ValveMask(self.max_mask() ^ mask.0);
        while let Some(v) = remaining.pop_lowest() {
            let time_left = time - node.distances[v.0] - 1;
            if time_left > 0 {
                let next_pressure = pressure + self.nodes[v.0].flow_rate * time_left;
                self.dfs(v, time_left, mask.set(v), next_pressure, max_pressures);
            }
        }
    }

    fn best_pressure_with_helper(&self, time_limit: i32) -> i32 {
        let subset_pressures = self.solve_for_subsets(time_limit);
        let max_mask = self.max_mask();
        self.iter_masks()
            .map(|mask| {
                let p1 = subset_pressures[mask.as_usize()];
                let p2 = subset_pressures[mask.complement(max_mask).as_usize()];
                p1 + p2
            })
            .max()
            .unwrap_or(0)
    }

    fn best_pressure(&self, time_limit: i32) -> i32 {
        let mut best = 0;
        self.dfs_bounded(self.start_id, time_limit, ValveMask::new(), 0, &mut best);
        best
    }

    fn upper_bound(&self, time: i32, mask: ValveMask) -> i32 {
        let mut bound = 0;
        let mut slot_time = time - 2;
        for &v in &self.by_flow_descending {
            if slot_time <= 0 {
                break;
            }
            if !mask.is_set(v) {
                bound += self.nodes[v.0].flow_rate * slot_time;
                slot_time -= 2;
            }
        }
        bound
    }

    fn dfs_bounded(&self, u: ValveId, time: i32, mask: ValveMask, pressure: i32, best: &mut i32) {
        *best = (*best).max(pressure);
        if pressure + self.upper_bound(time, mask) <= *best {
            return;
        }

        let node = &self.nodes[u.0];
        let mut remaining = ValveMask(self.max_mask() ^ mask.0);
        while let Some(v) = remaining.pop_lowest() {
            let time_left = time - node.distances[v.0] - 1;
            if time_left > 0 {
                let next_pressure = pressure + self.nodes[v.0].flow_rate * time_left;
                self.dfs_bounded(v, time_left, mask.set(v), next_pressure, best);
            }
        }
    }

    fn sos_dp(&self, mut f: Vec<i32>) -> Vec<i32> {
        for i in 0..self.flow_node_count {
            for mask in 0..self.mask_count() {
                if (mask & (1 << i)) != 0 {
                    f[mask] = f[mask].max(f[mask ^ (1 << i)]);
                }
            }
        }
        f
    }
}

fn part1(input: &str) -> i32 {
    ValveNetwork::parse(input).best_pressure(30)
}

fn part2(input: &str) -> i32 {
    ValveNetwork::parse(input).best_pressure_with_helper(26)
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
        assert_eq!(part1(TEST_INPUT_1), 1651);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 1580);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 1707);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 2213);
    }
}
