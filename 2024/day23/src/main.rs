const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

const LETTERS: usize = 26;
const NODE_COUNT: usize = LETTERS * LETTERS;
const WORDS: usize = NODE_COUNT.div_ceil(64);

#[derive(Clone, Copy, Default)]
struct NodeSet([u64; WORDS]);

impl NodeSet {
    fn insert(&mut self, node: usize) {
        self.0[node / 64] |= 1 << (node % 64);
    }

    fn remove(&mut self, node: usize) {
        self.0[node / 64] &= !(1 << (node % 64));
    }

    fn is_empty(&self) -> bool {
        self.0.iter().all(|&word| word == 0)
    }

    fn intersect(&self, other: &Self) -> Self {
        let mut out = [0; WORDS];
        for (slot, (a, b)) in out.iter_mut().zip(self.0.iter().zip(&other.0)) {
            *slot = a & b;
        }
        Self(out)
    }

    fn union(&self, other: &Self) -> Self {
        let mut out = [0; WORDS];
        for (slot, (a, b)) in out.iter_mut().zip(self.0.iter().zip(&other.0)) {
            *slot = a | b;
        }
        Self(out)
    }

    fn count(&self) -> u32 {
        self.0.iter().map(|word| word.count_ones()).sum()
    }

    fn iter(&self) -> impl Iterator<Item = usize> + '_ {
        self.0.iter().enumerate().flat_map(|(index, &word)| {
            let mut remaining = word;
            std::iter::from_fn(move || {
                if remaining == 0 {
                    return None;
                }
                let bit = remaining.trailing_zeros() as usize;
                remaining &= remaining - 1;
                Some(index * 64 + bit)
            })
        })
    }
}

struct Graph {
    neighbours: Vec<NodeSet>,
    present: NodeSet,
}

impl Graph {
    fn parse(input: &str) -> Self {
        let mut neighbours = vec![NodeSet::default(); NODE_COUNT];
        let mut present = NodeSet::default();

        for line in input.lines() {
            let bytes = line.as_bytes();
            assert!(
                bytes.len() == 5 && bytes[2] == b'-',
                "connection {line:?} has the form 'ab-cd'"
            );
            let a = Self::node_id(&bytes[0..2]);
            let b = Self::node_id(&bytes[3..5]);
            neighbours[a].insert(b);
            neighbours[b].insert(a);
            present.insert(a);
            present.insert(b);
        }

        Self {
            neighbours,
            present,
        }
    }

    fn node_id(name: &[u8]) -> usize {
        assert!(
            name.iter().all(u8::is_ascii_lowercase),
            "computer name {:?} is lowercase letters",
            String::from_utf8_lossy(name)
        );
        (name[0] - b'a') as usize * LETTERS + (name[1] - b'a') as usize
    }

    fn node_name(node: usize) -> [char; 2] {
        [
            (b'a' + u8::try_from(node / LETTERS).expect("node is below LETTERS squared")) as char,
            (b'a' + u8::try_from(node % LETTERS).expect("remainder is below LETTERS")) as char,
        ]
    }

    fn starts_with_t(node: usize) -> bool {
        node / LETTERS == (b't' - b'a') as usize
    }

    fn count_triangles_with_t(&self) -> usize {
        let mut count = 0;
        for a in self.present.iter() {
            for b in self.neighbours[a].iter().filter(|&b| b > a) {
                let common = self.neighbours[a].intersect(&self.neighbours[b]);
                count += common
                    .iter()
                    .filter(|&c| c > b)
                    .filter(|&c| {
                        Self::starts_with_t(a) || Self::starts_with_t(b) || Self::starts_with_t(c)
                    })
                    .count();
            }
        }
        count
    }

    fn expand(
        &self,
        clique: &mut Vec<usize>,
        mut candidates: NodeSet,
        mut excluded: NodeSet,
        best: &mut Vec<usize>,
    ) {
        if candidates.is_empty() {
            if excluded.is_empty() && clique.len() > best.len() {
                best.clone_from(clique);
            }
            return;
        }
        if clique.len() + candidates.count() as usize <= best.len() {
            return;
        }

        let pivot = candidates
            .union(&excluded)
            .iter()
            .max_by_key(|&node| candidates.intersect(&self.neighbours[node]).count())
            .expect("candidates is non-empty");
        let mut branches = candidates;
        for node in self.neighbours[pivot].iter() {
            branches.remove(node);
        }

        for node in branches.iter() {
            clique.push(node);
            self.expand(
                clique,
                candidates.intersect(&self.neighbours[node]),
                excluded.intersect(&self.neighbours[node]),
                best,
            );
            clique.pop();
            candidates.remove(node);
            excluded.insert(node);
        }
    }

    fn largest_clique(&self) -> Vec<usize> {
        let mut best = Vec::new();
        self.expand(&mut Vec::new(), self.present, NodeSet::default(), &mut best);
        best.sort_unstable();
        best
    }

    fn largest_clique_password(&self) -> String {
        let names: Vec<String> = self
            .largest_clique()
            .into_iter()
            .map(|node| Self::node_name(node).iter().collect())
            .collect();
        names.join(",")
    }
}

fn part1(input: &str) -> i32 {
    i32::try_from(Graph::parse(input).count_triangles_with_t()).expect("count fits in i32")
}

fn part2(input: &str) -> String {
    Graph::parse(input).largest_clique_password()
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
        assert_eq!(part1(TEST_INPUT_2), 1240);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), "co,de,ka,ta");
    }

    #[test]
    fn test2_part2() {
        assert_eq!(
            part2(TEST_INPUT_2),
            "am,aq,by,ge,gf,ie,mr,mt,rw,sn,te,yi,zb"
        );
    }
}
