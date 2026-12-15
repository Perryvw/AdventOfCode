use std::{collections::HashSet, fs};

use crate::{
    aoc::AocSolution,
    common::{Offset, Point},
};

pub struct Day7;

#[derive(Eq, PartialEq, Clone)]
struct LocationInstruction<'a> {
    location: &'a str,
    instruction: LocationInstructionKind<'a>,
}
#[derive(Eq, PartialEq, Clone)]
enum LocationInstructionKind<'a> {
    At(Point<i64>),
    From(&'a str, Offset),
    Between(&'a str, &'a str),
}

type InstructionsList<'a> = Vec<LocationInstruction<'a>>;

impl AocSolution for Day7 {
    fn data_path(&self) -> &str {
        "data/day7.txt"
    }

    fn calculate(&self, input: &str) -> (String, String) {
        let mut instructions: InstructionsList = Vec::new();

        for line in input.lines() {
            let parts: Vec<&str> = line.split(' ').collect();
            if parts[2] == "at" {
                let point = parse_coord(parts[3]);
                instructions.push(LocationInstruction {
                    location: parts[0],
                    instruction: LocationInstructionKind::At(point),
                });
            } else if parts[2] == "between" {
                instructions.push(LocationInstruction {
                    location: parts[0],
                    instruction: LocationInstructionKind::Between(parts[3], parts[5]),
                });
            } else {
                assert!(parts[3] == "from");
                let point = parse_coord(parts[2]);
                instructions.push(LocationInstruction {
                    location: parts[0],
                    instruction: LocationInstructionKind::From(parts[4], point),
                });
            }
        }

        let p1 = find_location("SHOVEL", &instructions).unwrap();

        // Solve p2 by feeding the problem to z3
        let sat_inp = to_z3_inp(&instructions);
        fs::write("sat.z3", sat_inp).unwrap();

        return (p1.to_string(), "z3".to_string());
    }
}

fn find_location<'a>(name: &'a str, map: &InstructionsList<'a>) -> Option<Point<i64>> {
    for instruction in map.iter() {
        if instruction.location == name {
            match instruction.instruction {
                LocationInstructionKind::At(at) => {
                    return Some(at);
                }
                LocationInstructionKind::Between(a, b) => {
                    let loc_a = find_location(a, map);
                    let loc_b = find_location(b, map);
                    if let Some(a) = loc_a
                        && let Some(b) = loc_b
                    {
                        return Some((a + b) / 2);
                    }
                }
                LocationInstructionKind::From(a, offset) => {
                    if let Some(loc_a) = find_location(a, map) {
                        return Some(Point {
                            x: loc_a.x + offset.x,
                            y: loc_a.y + offset.y,
                        });
                    }
                }
            }
        }
    }
    None
}

fn to_z3_inp(instructions: &InstructionsList) -> String {
    let mut sat_inp = String::new();
    let mut seen: HashSet<&str> = HashSet::new();
    for instruction in instructions.iter() {
        for name in instruction_names(&instruction) {
            if seen.insert(name) {
                // NOTE: These NEED to be reals, otherwise the calculation does not work!
                sat_inp.push_str(&format!("(declare-const {}_x Real)\n", name));
                sat_inp.push_str(&format!("(declare-const {}_y Real)\n", name));
            }
        }
    }
    for instruction in instructions {
        match instruction.instruction {
            LocationInstructionKind::At(p) => {
                sat_inp.push_str(&format!(
                    "(assert (= {}_x {}))\n",
                    instruction.location, p.x
                ));
                sat_inp.push_str(&format!(
                    "(assert (= {}_y {}))\n",
                    instruction.location, p.y
                ));
            }
            LocationInstructionKind::From(other, offset) => {
                sat_inp.push_str(&format!(
                    "(assert (= {}_x (+ {}_x {})))\n",
                    instruction.location, other, offset.x
                ));
                sat_inp.push_str(&format!(
                    "(assert (= {}_y (+ {}_y {})))\n",
                    instruction.location, other, offset.y
                ));
            }
            LocationInstructionKind::Between(a, b) => {
                sat_inp.push_str(&format!(
                    "(assert (= (* 2 {}_x) (+ {}_x {}_x)))\n",
                    instruction.location, a, b
                ));
                sat_inp.push_str(&format!(
                    "(assert (= (* 2 {}_y) (+ {}_y {}_y)))\n",
                    instruction.location, a, b
                ));
            }
        }
    }
    sat_inp.push_str(&format!("(check-sat)\n"));
    sat_inp.push_str(&format!("(get-model)"));

    return sat_inp;
}

fn instruction_names<'a>(instruction: &LocationInstruction<'a>) -> Vec<&'a str> {
    match instruction.instruction {
        LocationInstructionKind::At(_) => vec![instruction.location],
        LocationInstructionKind::Between(a, b) => vec![instruction.location, a, b],
        LocationInstructionKind::From(a, _) => vec![instruction.location, a],
    }
}

fn parse_coord(coord_str: &str) -> Point<i64> {
    let mut coord = coord_str.split(',');
    Point {
        x: coord.next().unwrap().parse().unwrap(),
        y: coord.next().unwrap().parse().unwrap(),
    }
}

#[cfg(test)]
mod tests {
    use crate::{aoc::AocSolution, day7::Day7};

    const EXAMPLE_INPUT: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn example1() {
        assert_eq!("10185,13797".to_string(), Day7.calculate(&EXAMPLE_INPUT).0);
    }

    #[test]
    fn example2() {
        assert_eq!("186276".to_string(), Day7.calculate(&EXAMPLE_INPUT).1);
    }
}
