const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

struct HailStorm {
    hail: Vec<Hail>,
}

impl HailStorm {
    fn parse(input: &str) -> Self {
        let hail = input.lines().map(Hail::parse).collect();

        Self { hail }
    }

    fn get_collision_count(&self, min: f64, max: f64) -> usize {
        let mut collisions = 0;
        for i in 0..self.hail.len() - 1 {
            for j in i + 1..self.hail.len() {
                let hail1 = &self.hail[i];
                let hail2 = &self.hail[j];
                if let Some(p) = hail1.find_intersection(hail2)
                    && p.x >= min
                    && p.x <= max
                    && p.y >= min
                    && p.y <= max
                {
                    collisions += 1;
                }
            }
        }
        collisions
    }

    fn get_magic_stone(&self) -> f64 {
        let h1 = self.hail[0].clone();
        let mut h2 = self.hail[0].clone();
        let mut h3 = self.hail[0].clone();

        if let Some(stone) = self.hail[1..self.hail.len() - 1]
            .iter()
            .find(|stone| h1.velocity.not_linear(&stone.velocity))
        {
            h2 = stone.clone();
        }

        for j in (1..self.hail.len()).rev() {
            if h1.velocity.not_linear(&self.hail[j].velocity)
                && h2.velocity.not_linear(&self.hail[j].velocity)
            {
                h3 = self.hail[j].clone();
                break;
            }
        }

        let magic_rock = HailStorm::find_rock(&h1, &h2, &h3);

        (magic_rock.0.x + magic_rock.0.y + magic_rock.0.z) / magic_rock.1
    }

    fn find_rock(h1: &Hail, h2: &Hail, h3: &Hail) -> (Point3D, f64) {
        let (plane_a, size_a) = h1.find_plane(h2);
        let (plane_b, size_b) = h1.find_plane(h3);
        let (plane_c, size_c) = h2.find_plane(h3);

        let mut rock_velocity = HailStorm::lin(
            size_a,
            &plane_b.cross(&plane_c),
            size_b,
            &plane_c.cross(&plane_a),
            size_c,
            &plane_a.cross(&plane_b),
        );
        let determinant = plane_a.dot(&plane_b.cross(&plane_c));

        rock_velocity = Point3D {
            x: (rock_velocity.x / determinant).round(),
            y: (rock_velocity.y / determinant).round(),
            z: (rock_velocity.z / determinant).round(),
        };

        let w1 = h1.velocity.sub(&rock_velocity);
        let w2 = h2.velocity.sub(&rock_velocity);
        let ww = w1.cross(&w2);

        let weight_e = ww.dot(&h2.position.cross(&w2));
        let weight_f = ww.dot(&h1.position.cross(&w1));
        let weight_g = h1.position.dot(&ww);
        let norm = ww.dot(&ww);

        let rock = HailStorm::lin(weight_e, &w1, -weight_f, &w2, weight_g, &ww);
        (rock, norm)
    }

    fn lin(
        first_scale: f64,
        first: &Point3D,
        second_scale: f64,
        second: &Point3D,
        third_scale: f64,
        third: &Point3D,
    ) -> Point3D {
        let x = first_scale * first.x + second_scale * second.x + third_scale * third.x;
        let y = first_scale * first.y + second_scale * second.y + third_scale * third.y;
        let z = first_scale * first.z + second_scale * second.z + third_scale * third.z;
        Point3D { x, y, z }
    }
}

#[derive(Debug, Clone)]
struct Hail {
    position: Point3D,
    velocity: Point3D,
}

impl Hail {
    fn parse(input: &str) -> Self {
        let (position, velocity) = input.split_once('@').expect("position @ velocity");

        Self {
            position: Point3D::parse(position),
            velocity: Point3D::parse(velocity),
        }
    }

    fn find_plane(&self, other: &Hail) -> (Point3D, f64) {
        let p12 = self.position.sub(&other.position);
        let v12 = self.velocity.sub(&other.velocity);
        let vv = self.velocity.cross(&other.velocity);
        (p12.cross(&v12), p12.dot(&vv))
    }

    fn point_at_parameter(&self, t: f64) -> Point3D {
        Point3D {
            x: self.position.x + t * self.velocity.x,
            y: self.position.y + t * self.velocity.y,
            z: self.position.z + t * self.velocity.z,
        }
    }

    fn find_intersection(&self, other: &Hail) -> Option<Point3D> {
        let det = self.velocity.x * other.velocity.y - self.velocity.y * other.velocity.x;

        if det.abs() < 1e-10 {
            None
        } else {
            let t1 = ((other.position.x - self.position.x) * other.velocity.y
                - (other.position.y - self.position.y) * other.velocity.x)
                / det;
            let t2 = ((other.position.x - self.position.x) * self.velocity.y
                - (other.position.y - self.position.y) * self.velocity.x)
                / det;

            if t1 >= 0.0 && t2 >= 0.0 {
                Some(self.point_at_parameter(t1))
            } else {
                None
            }
        }
    }
}

#[derive(Debug, Clone)]
struct Point3D {
    x: f64,
    y: f64,
    z: f64,
}

impl Point3D {
    fn parse(input: &str) -> Self {
        let coords: Vec<&str> = input.split(',').collect();
        assert_eq!(coords.len(), 3, "bad point {input:?}");

        Self {
            x: coords[0].trim().parse().unwrap(),
            y: coords[1].trim().parse().unwrap(),
            z: coords[2].trim().parse().unwrap(),
        }
    }

    fn cross(&self, other: &Point3D) -> Point3D {
        Point3D {
            x: self.y * other.z - self.z * other.y,
            y: self.z * other.x - self.x * other.z,
            z: self.x * other.y - self.y * other.x,
        }
    }

    fn dot(&self, other: &Point3D) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    fn sub(&self, other: &Point3D) -> Point3D {
        Point3D {
            x: self.x - other.x,
            y: self.y - other.y,
            z: self.z - other.z,
        }
    }

    fn not_linear(&self, other: &Point3D) -> bool {
        let cross = self.cross(other);
        cross.x != 0.0 || cross.y != 0.0 || cross.z != 0.0
    }
}

fn part1(input: &str, min_bound: f64, max_bound: f64) -> usize {
    HailStorm::parse(input).get_collision_count(min_bound, max_bound)
}

fn part2(input: &str) -> f64 {
    HailStorm::parse(input).get_magic_stone()
}

fn main() {
    println!("Part 1 test 1: {}", part1(TEST_INPUT_1, 7.0, 27.0));
    println!(
        "Part 1 test 2: {}",
        part1(TEST_INPUT_2, 200_000_000_000_000.0, 400_000_000_000_000.0)
    );

    println!("Part 2 test 1: {}", part2(TEST_INPUT_1));
    println!("Part 2 test 2: {}", part2(TEST_INPUT_2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1_part1() {
        assert_eq!(part1(TEST_INPUT_1, 7.0, 27.0), 2);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(
            part1(TEST_INPUT_2, 200_000_000_000_000.0, 400_000_000_000_000.0),
            27732
        );
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(TEST_INPUT_1), 47.0);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), 641_619_849_766_168.0);
    }
}
