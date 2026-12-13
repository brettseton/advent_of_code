const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

#[derive(Debug, Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
    z: i32,
}

impl Point {
    fn parse(s: &str) -> Self {
        let mut parts = s
            .split(',')
            .map(|p| p.parse().expect("coordinates are integers"));
        Point {
            x: parts.next().expect("a point has an x coordinate"),
            y: parts.next().expect("a point has a y coordinate"),
            z: parts.next().expect("a point has a z coordinate"),
        }
    }

    fn distance_squared(&self, other: &Point) -> u64 {
        let dx = i64::from(self.x - other.x);
        let dy = i64::from(self.y - other.y);
        let dz = i64::from(self.z - other.z);
        (dx * dx + dy * dy + dz * dz).cast_unsigned()
    }
}

struct Boxes {
    points: Vec<Point>,
}

impl Boxes {
    const INDEX_BITS: u32 = 10;
    const DISTANCE_BITS: u32 = 64 - 2 * Self::INDEX_BITS;

    fn parse(input: &str) -> Self {
        let points: Vec<Point> = input
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(Point::parse)
            .collect();
        assert!(
            points.len() <= 1 << Self::INDEX_BITS,
            "{} boxes exceed the {}-bit index",
            points.len(),
            Self::INDEX_BITS
        );
        Boxes { points }
    }

    fn unpack(key: u64) -> (usize, usize) {
        let mask = (1 << Self::INDEX_BITS) - 1;
        (
            usize::try_from((key >> Self::INDEX_BITS) & mask).expect("masked to INDEX_BITS"),
            usize::try_from(key & mask).expect("masked to INDEX_BITS"),
        )
    }

    fn packed_pairs(&self) -> Vec<u64> {
        let n = self.points.len();
        let mut keys = Vec::with_capacity(n * n.saturating_sub(1) / 2);
        for i in 0..n {
            for j in (i + 1)..n {
                let dist = self.points[i].distance_squared(&self.points[j]);
                assert!(
                    dist < 1 << Self::DISTANCE_BITS,
                    "squared distance {dist} exceeds {} bits",
                    Self::DISTANCE_BITS
                );
                keys.push(
                    (dist << (2 * Self::INDEX_BITS)) | ((i as u64) << Self::INDEX_BITS) | j as u64,
                );
            }
        }
        keys
    }

    fn nearest_pairs(&self, count: usize) -> Vec<(usize, usize)> {
        let mut keys = self.packed_pairs();
        let count = count.min(keys.len());
        if count == 0 {
            return Vec::new();
        }
        keys.select_nth_unstable(count - 1);
        keys.truncate(count);
        keys.sort_unstable();
        keys.into_iter().map(Self::unpack).collect()
    }

    fn circuit_product(&self, target_connections: usize) -> i32 {
        let mut uf = UnionFind::new(self.points.len());
        for (i, j) in self.nearest_pairs(target_connections) {
            uf.union(i, j);
        }
        uf.top_n_circuits(3)
            .map(|sizes| {
                i32::try_from(sizes.iter().product::<usize>()).expect("circuit product fits in i32")
            })
            .expect("fewer than 3 circuits")
    }

    fn last_edge_x_product(&self) -> i32 {
        let (i, j) = self.last_mst_edge().expect("fewer than 2 boxes");
        self.points[i].x * self.points[j].x
    }

    fn last_mst_edge(&self) -> Option<(usize, usize)> {
        let n = self.points.len();
        if n < 2 {
            return None;
        }
        let mut in_tree = vec![false; n];
        let mut best = vec![u64::MAX; n];
        let mut best_from = vec![0usize; n];
        in_tree[0] = true;
        for j in 1..n {
            best[j] = self.points[0].distance_squared(&self.points[j]);
        }
        let mut longest = (0u64, 0usize, 0usize);
        for _ in 1..n {
            let mut next = usize::MAX;
            let mut next_dist = u64::MAX;
            for j in 0..n {
                if !in_tree[j] && best[j] < next_dist {
                    next_dist = best[j];
                    next = j;
                }
            }
            in_tree[next] = true;
            if next_dist > longest.0 {
                longest = (next_dist, best_from[next], next);
            }
            for j in 0..n {
                if !in_tree[j] {
                    let d = self.points[next].distance_squared(&self.points[j]);
                    if d < best[j] {
                        best[j] = d;
                        best_from[j] = next;
                    }
                }
            }
        }
        Some((longest.1, longest.2))
    }
}

struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl UnionFind {
    fn new(n: usize) -> Self {
        UnionFind {
            parent: (0..n).collect(),
            size: vec![1; n],
        }
    }

    fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            self.parent[x] = self.find(self.parent[x]);
        }
        self.parent[x]
    }

    fn union(&mut self, x: usize, y: usize) {
        let root_x = self.find(x);
        let root_y = self.find(y);
        if root_x == root_y {
            return;
        }
        let (big, small) = if self.size[root_x] < self.size[root_y] {
            (root_y, root_x)
        } else {
            (root_x, root_y)
        };
        self.parent[small] = big;
        self.size[big] += self.size[small];
    }

    fn top_n_circuits(&self, n: usize) -> Option<Vec<usize>> {
        let mut sizes: Vec<usize> = (0..self.parent.len())
            .filter(|&i| self.parent[i] == i)
            .map(|i| self.size[i])
            .collect();
        if sizes.len() < n {
            return None;
        }
        sizes.sort_unstable_by(|a, b| b.cmp(a));
        sizes.truncate(n);
        Some(sizes)
    }
}

fn part1(input: &str, target_connections: usize) -> i32 {
    Boxes::parse(input).circuit_product(target_connections)
}

fn part2(input: &str) -> i32 {
    Boxes::parse(input).last_edge_x_product()
}

fn main() {
    println!("Part 1 test 1: {}", part1(TEST_INPUT_1, 10));
    println!("Part 1 test 2: {}", part1(TEST_INPUT_2, 1000));

    println!("Part 2 test 1: {}", part2(TEST_INPUT_1));
    println!("Part 2 test 2: {}", part2(TEST_INPUT_2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1_part1() {
        assert_eq!(part1(TEST_INPUT_1, 10), 40);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2, 1000), 68112);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 25272);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 44_543_856);
    }
}
