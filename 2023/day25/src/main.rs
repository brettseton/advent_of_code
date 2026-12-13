use std::collections::VecDeque;

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

struct WireDiagram {
    heads: Vec<usize>,
    starts: Vec<usize>,
    order: Vec<usize>,
}

struct Flow<'a> {
    diagram: &'a WireDiagram,
    capacity: Vec<u8>,
    parent_arc: Vec<usize>,
    queue: VecDeque<usize>,
}

impl WireDiagram {
    const TARGET_CUT: usize = 3;
    const UNSET: usize = usize::MAX;
    const NAME_SPACE: usize = 26 * 26 * 26;

    fn name_key(name: &str) -> usize {
        let bytes = name.as_bytes();
        assert!(
            bytes.len() == 3 && bytes.iter().all(u8::is_ascii_lowercase),
            "component name {name:?} is three lowercase letters"
        );
        bytes
            .iter()
            .fold(0, |key, byte| key * 26 + usize::from(byte - b'a'))
    }

    fn parse(input: &str) -> Self {
        let mut ids = vec![Self::UNSET; Self::NAME_SPACE];
        let mut vertex_count = 0;
        let mut edges: Vec<(usize, usize)> = Vec::new();
        let mut id_of = |name: &str| {
            let key = Self::name_key(name);
            if ids[key] == Self::UNSET {
                ids[key] = vertex_count;
                vertex_count += 1;
            }
            ids[key]
        };
        for line in input.lines() {
            let (label, links) = line.split_once(':').expect("label: links");
            let from = id_of(label.trim());
            for link in links.split_whitespace() {
                edges.push((from, id_of(link)));
            }
        }

        let mut arc_heads = Vec::with_capacity(edges.len() * 2);
        let mut arc_tails = Vec::with_capacity(edges.len() * 2);
        for &(a, b) in &edges {
            arc_tails.push(a);
            arc_heads.push(b);
            arc_tails.push(b);
            arc_heads.push(a);
        }
        let mut arc_starts = vec![0; vertex_count + 1];
        for &tail in &arc_tails {
            arc_starts[tail + 1] += 1;
        }
        for v in 0..vertex_count {
            arc_starts[v + 1] += arc_starts[v];
        }
        let mut cursor = arc_starts.clone();
        let mut arc_order = vec![0; arc_heads.len()];
        for (arc, &tail) in arc_tails.iter().enumerate() {
            arc_order[cursor[tail]] = arc;
            cursor[tail] += 1;
        }
        Self {
            heads: arc_heads,
            starts: arc_starts,
            order: arc_order,
        }
    }

    fn vertex_count(&self) -> usize {
        self.starts.len() - 1
    }

    fn arcs_from(&self, vertex: usize) -> &[usize] {
        &self.order[self.starts[vertex]..self.starts[vertex + 1]]
    }

    fn get_sum(&self) -> usize {
        let n = self.vertex_count();
        let mut flow = Flow::new(self);
        let source = 0;
        for target in 1..n {
            if let Some(source_side) = flow.cut_of_size(source, target, Self::TARGET_CUT) {
                return source_side * (n - source_side);
            }
        }
        panic!("No cut of size 3 found");
    }
}

impl<'a> Flow<'a> {
    fn new(diagram: &'a WireDiagram) -> Self {
        let n = diagram.vertex_count();
        Self {
            diagram,
            capacity: vec![1; diagram.heads.len()],
            parent_arc: vec![WireDiagram::UNSET; n],
            queue: VecDeque::with_capacity(n),
        }
    }

    fn reachable_count(&mut self, source: usize, target: usize) -> usize {
        self.parent_arc.fill(WireDiagram::UNSET);
        self.queue.clear();
        self.queue.push_back(source);
        let mut seen = 1;
        self.parent_arc[source] = source;
        while let Some(u) = self.queue.pop_front() {
            for &arc in self.diagram.arcs_from(u) {
                let v = self.diagram.heads[arc];
                if self.capacity[arc] > 0 && self.parent_arc[v] == WireDiagram::UNSET {
                    self.parent_arc[v] = arc;
                    seen += 1;
                    if v == target {
                        return seen;
                    }
                    self.queue.push_back(v);
                }
            }
        }
        seen
    }

    fn cut_of_size(&mut self, source: usize, target: usize, size: usize) -> Option<usize> {
        self.capacity.fill(1);
        let mut total = 0;
        loop {
            let seen = self.reachable_count(source, target);
            if self.parent_arc[target] == WireDiagram::UNSET {
                return (total == size).then_some(seen);
            }
            total += 1;
            if total > size {
                return None;
            }
            let mut v = target;
            while v != source {
                let arc = self.parent_arc[v];
                self.capacity[arc] -= 1;
                self.capacity[arc ^ 1] += 1;
                v = self.diagram.heads[arc ^ 1];
            }
        }
    }
}

fn part1(input: &str) -> usize {
    WireDiagram::parse(input).get_sum()
}

fn main() {
    println!("Part 1 test 1: {}", part1(TEST_INPUT_1));
    println!("Part 1 test 2: {}", part1(TEST_INPUT_2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1_part1() {
        assert_eq!(part1(TEST_INPUT_1), 54);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 562_912);
    }
}
