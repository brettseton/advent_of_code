use std::collections::HashMap;

const TEST_INPUT_1: &str = include_str!("../input/test1.txt");
const TEST_INPUT_2: &str = include_str!("../input/test2.txt");

#[derive(Debug, PartialEq, Eq)]
enum Gate {
    And(String, String, String),
    Or(String, String, String),
    Xor(String, String, String),
}

impl Gate {
    fn inputs(&self) -> (&str, &str) {
        match self {
            Gate::And(in1, in2, _) | Gate::Or(in1, in2, _) | Gate::Xor(in1, in2, _) => (in1, in2),
        }
    }

    fn output(&self) -> &str {
        match self {
            Gate::And(_, _, out) | Gate::Or(_, _, out) | Gate::Xor(_, _, out) => out,
        }
    }
}

type Circuit = HashMap<String, bool>;

struct Device {
    initial_values: Circuit,
    gates: Vec<Gate>,
}

impl Device {
    fn parse(input: &str) -> Self {
        let mut initial_values = HashMap::new();
        let mut gates = Vec::new();
        let mut parsing_gates = false;

        for line in input.lines() {
            if line.is_empty() {
                parsing_gates = true;
                continue;
            }

            if parsing_gates {
                let (gate_def, output) = line.split_once(" -> ").expect("Invalid gate format");
                let parts: Vec<&str> = gate_def.split_whitespace().collect();

                if parts.len() == 3 {
                    let gate = match parts[1] {
                        "AND" => Gate::And(
                            parts[0].to_string(),
                            parts[2].to_string(),
                            output.trim().to_string(),
                        ),
                        "OR" => Gate::Or(
                            parts[0].to_string(),
                            parts[2].to_string(),
                            output.trim().to_string(),
                        ),
                        "XOR" => Gate::Xor(
                            parts[0].to_string(),
                            parts[2].to_string(),
                            output.trim().to_string(),
                        ),
                        op => panic!("Unknown gate operator: {op}"),
                    };
                    gates.push(gate);
                }
            } else {
                let (wire, value) = line.split_once(": ").expect("Invalid initial value format");
                initial_values.insert(
                    wire.to_string(),
                    value.parse::<u8>().expect("initial values are 0 or 1") == 1,
                );
            }
        }

        Self {
            initial_values,
            gates,
        }
    }

    fn simulate(&self) -> Circuit {
        let mut values = self.initial_values.clone();
        let mut changed = true;

        while changed {
            changed = false;
            for gate in &self.gates {
                let (in1, in2) = gate.inputs();
                if let (Some(&v1), Some(&v2)) = (values.get(in1), values.get(in2)) {
                    let result = match gate {
                        Gate::And(_, _, _) => v1 && v2,
                        Gate::Or(_, _, _) => v1 || v2,
                        Gate::Xor(_, _, _) => v1 ^ v2,
                    };

                    let out = gate.output();
                    if values.get(out).copied() != Some(result) {
                        values.insert(out.to_string(), result);
                        changed = true;
                    }
                }
            }
        }

        values
    }

    fn z_number(values: &Circuit) -> i64 {
        let mut result = 0;
        let mut bit = 0;

        while let Some(&value) = values.get(&format!("z{bit:02}")) {
            if value {
                result |= 1 << bit;
            }
            bit += 1;
        }

        result
    }

    fn output_number(&self) -> i64 {
        Self::z_number(&self.simulate())
    }

    fn highest_z_wire(&self) -> String {
        self.gates
            .iter()
            .filter_map(|gate| {
                let out = gate.output();
                if out.starts_with('z') {
                    out.strip_prefix('z')
                        .and_then(|num_str| num_str.parse::<u32>().ok())
                        .map(|num| (num, out.to_string()))
                } else {
                    None
                }
            })
            .max_by_key(|(num, _)| *num)
            .map_or_else(|| "z00".to_string(), |(_, wire)| wire)
    }

    fn faulty_gates(&self) -> Vec<String> {
        let gates = &self.gates;
        let mut faulty_gates = Vec::new();
        let last_z_wire = self.highest_z_wire();

        for gate in gates {
            let (in1, in2) = gate.inputs();
            let out = gate.output();

            if out.starts_with('z') && out != last_z_wire && !matches!(gate, Gate::Xor(_, _, _)) {
                faulty_gates.push(out.to_string());
            }

            let has_xy_input = in1.starts_with('x')
                || in1.starts_with('y')
                || in2.starts_with('x')
                || in2.starts_with('y');
            if !out.starts_with('z') && !has_xy_input && matches!(gate, Gate::Xor(_, _, _)) {
                faulty_gates.push(out.to_string());
            }

            if matches!(gate, Gate::Xor(_, _, _))
                && has_xy_input
                && !(in1.ends_with("00") && in2.ends_with("00"))
            {
                let feeds_into_xor = gates.iter().any(|other| {
                    matches!(other, Gate::Xor(other_in1, other_in2, _) if other_in1 == out || other_in2 == out)
                });
                if !feeds_into_xor {
                    faulty_gates.push(out.to_string());
                }
            }

            if matches!(gate, Gate::And(_, _, _))
                && has_xy_input
                && !(in1.ends_with("00") && in2.ends_with("00"))
            {
                let feeds_into_or = gates.iter().any(|other| {
                    matches!(other, Gate::Or(other_in1, other_in2, _) if other_in1 == out || other_in2 == out)
                });
                if !feeds_into_or {
                    faulty_gates.push(out.to_string());
                }
            }
        }

        faulty_gates.sort();
        faulty_gates.dedup();
        faulty_gates
    }

    fn faulty_gate_list(&self) -> String {
        self.faulty_gates().join(",")
    }
}

fn part1(input: &str) -> i64 {
    Device::parse(input).output_number()
}

fn part2(input: &str) -> String {
    Device::parse(input).faulty_gate_list()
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
        assert_eq!(part1(TEST_INPUT_1), 2024);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(TEST_INPUT_2), 69_201_640_933_606);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(
            part2(TEST_INPUT_1),
            "ffh,mjb,tgd,wpb,z02,z03,z05,z06,z07,z08,z10,z11"
        );
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(TEST_INPUT_2), "dhq,hbs,jcp,kfp,pdg,z18,z22,z27");
    }
}
