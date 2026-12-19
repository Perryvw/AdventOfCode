use crate::aoc::AocSolution;

pub struct Day11;

enum Comparison {
    IfSmallerThan(i64),
    IfGreaterThan(i64),
}
enum Instruction {
    Add(i64, Option<Comparison>),
    SubV(i64, Option<Comparison>),
    SubAcc(i64, Option<Comparison>),
}

impl AocSolution for Day11 {
    fn data_path(&self) -> &str {
        "data/day11.txt"
    }

    fn calculate(&self, input: &str) -> (String, String) {
        let instructions: Vec<Instruction> = input.lines().map(parse_instruction).collect();

        let mut acc: i64 = 2026;
        for instruction in instructions.iter() {
            acc = apply_instruction(instruction, acc);
        }

        let mut target = vec![(2026, 2026)];
        for instruction in instructions.iter().rev() {
            target = combine_ranges(apply_backwards(target, &instruction));
        }

        let p2: usize = target.iter().map(|r| range_length(*r)).sum();

        return (acc.to_string(), p2.to_string());
    }
}

fn apply_instruction(instruction: &Instruction, accumulator: i64) -> i64 {
    match instruction {
        Instruction::Add(v, comparison) => match comparison {
            None => accumulator + v,
            Some(Comparison::IfGreaterThan(comp)) => {
                if accumulator > *comp {
                    accumulator + v
                } else {
                    accumulator
                }
            }
            Some(Comparison::IfSmallerThan(comp)) => {
                if accumulator < *comp {
                    accumulator + v
                } else {
                    accumulator
                }
            }
        },
        Instruction::SubV(v, comparison) => match comparison {
            None => accumulator - v,
            Some(Comparison::IfGreaterThan(comp)) => {
                if accumulator > *comp {
                    accumulator - v
                } else {
                    accumulator
                }
            }
            Some(Comparison::IfSmallerThan(comp)) => {
                if accumulator < *comp {
                    accumulator - v
                } else {
                    accumulator
                }
            }
        },
        Instruction::SubAcc(v, comparison) => match comparison {
            None => v - accumulator,
            Some(Comparison::IfGreaterThan(comp)) => {
                if accumulator > *comp {
                    v - accumulator
                } else {
                    accumulator
                }
            }
            Some(Comparison::IfSmallerThan(comp)) => {
                if accumulator < *comp {
                    v - accumulator
                } else {
                    accumulator
                }
            }
        },
    }
}

type Range = (i64, i64);

fn apply_backwards(goals: Vec<Range>, instruction: &Instruction) -> Vec<Range> {
    match instruction {
        Instruction::Add(v, comparison) => match comparison {
            None => return goals.iter().map(|(min, max)| (min - v, max - v)).collect(),
            Some(Comparison::IfGreaterThan(comp)) => {
                let mut ranges = Vec::new();
                for (min, max) in goals {
                    let range_below_v = (min, i64::min(max, *comp));
                    let range_above_v = (i64::max(min - v, comp + 1), max - v);

                    if !is_empty(range_below_v) {
                        ranges.push(range_below_v);
                    }
                    if !is_empty(range_above_v) {
                        ranges.push(range_above_v);
                    }
                }
                return ranges;
            }
            Some(Comparison::IfSmallerThan(comp)) => {
                let mut ranges = Vec::new();
                for (min, max) in goals {
                    let range_below_v = (min - v, i64::min(max - v, *comp - 1));
                    let range_above_v = (i64::max(min, *comp), max);

                    if !is_empty(range_below_v) {
                        ranges.push(range_below_v);
                    }
                    if !is_empty(range_above_v) {
                        ranges.push(range_above_v);
                    }
                }
                return ranges;
            }
        },
        Instruction::SubV(v, comparison) => match comparison {
            None => return goals.iter().map(|(min, max)| (min + v, max + v)).collect(),
            Some(Comparison::IfGreaterThan(comp)) => {
                let mut ranges = Vec::new();
                for (min, max) in goals {
                    let range_below_v = (min, i64::min(max, *comp));
                    let range_above_v = (i64::max(min + v, comp + 1), max + v);

                    if !is_empty(range_below_v) {
                        ranges.push(range_below_v);
                    }
                    if !is_empty(range_above_v) {
                        ranges.push(range_above_v);
                    }
                }
                return ranges;
            }
            Some(Comparison::IfSmallerThan(comp)) => {
                let mut ranges = Vec::new();
                for (min, max) in goals {
                    let range_below_v = (min + v, i64::min(max + v, *comp - 1));
                    let range_above_v = (i64::max(min, *comp), max);

                    if !is_empty(range_below_v) {
                        ranges.push(range_below_v);
                    }
                    if !is_empty(range_above_v) {
                        ranges.push(range_above_v);
                    }
                }
                return ranges;
            }
        },
        Instruction::SubAcc(v, comparison) => match comparison {
            None => return goals.iter().map(|(min, max)| (v - max, v - min)).collect(),
            Some(Comparison::IfGreaterThan(comp)) => {
                let mut ranges = Vec::new();
                for (min, max) in goals {
                    let range_below_v = (min, i64::min(max, *comp));
                    let range_above_v = (i64::max(v - max, comp + 1), v - min);

                    if !is_empty(range_below_v) {
                        ranges.push(range_below_v);
                    }
                    if !is_empty(range_above_v) {
                        ranges.push(range_above_v);
                    }
                }
                return ranges;
            }
            Some(Comparison::IfSmallerThan(comp)) => {
                let mut ranges = Vec::new();
                for (min, max) in goals {
                    let range_below_v = (v - max, i64::min(v - min, *comp - 1));
                    let range_above_v = (i64::max(min, *comp), max);

                    if !is_empty(range_below_v) {
                        ranges.push(range_below_v);
                    }
                    if !is_empty(range_above_v) {
                        ranges.push(range_above_v);
                    }
                }
                return ranges;
            }
        },
    }
}

fn combine_ranges(ranges: Vec<Range>) -> Vec<Range> {
    let mut current = ranges;
    current.sort_unstable_by_key(|&(min, _)| min);

    let mut merged: Vec<Range> = Vec::with_capacity(current.len());

    for range in current.iter() {
        if let Some(last) = merged.last_mut() {
            if overlap(*range, *last) {
                *last = combine(*range, *last);
                continue;
            }
        }
        merged.push(*range);
    }

    return merged;
}

fn is_empty((min, max): Range) -> bool {
    min > max
}

fn range_length((min, max): Range) -> usize {
    if min > max {
        return 0;
    }

    (max - min + 1) as usize
}

fn overlap((min1, max1): Range, (min2, max2): Range) -> bool {
    min1 - 1 <= max2 && max1 >= min2 - 1
}

fn combine((min1, max1): Range, (min2, max2): Range) -> Range {
    (i64::min(min1, min2), i64::max(max1, max2))
}

fn parse_instruction(str: &str) -> Instruction {
    let mut split = str.split(' ');
    split.next();
    split.next();
    let arg1 = split.next().unwrap();
    let op = split.next().unwrap();
    let arg2 = split.next().unwrap();

    let comparison = if split.next().is_some() {
        split.next();
        let comparison_op = split.next().unwrap();
        let arg3: i64 = split.next().unwrap().parse().ok().unwrap();

        if comparison_op == "<" {
            Some(Comparison::IfSmallerThan(arg3))
        } else {
            Some(Comparison::IfGreaterThan(arg3))
        }
    } else {
        None
    };

    if op == "+" {
        let val = if arg1 == "acc" {
            arg2.parse().unwrap()
        } else {
            arg1.parse().unwrap()
        };

        return Instruction::Add(val, comparison);
    } else {
        assert!(op == "-");
        if arg1 == "acc" {
            let val = arg2.parse().unwrap();
            return Instruction::SubV(val, comparison);
        } else {
            let val = arg1.parse().unwrap();
            return Instruction::SubAcc(val, comparison);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        aoc::AocSolution,
        day11::{
            Comparison, Day11, Instruction, apply_backwards, combine, combine_ranges, overlap,
        },
    };

    const EXAMPLE_INPUT: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[test]
    fn examplep1() {
        assert_eq!("3545".to_string(), Day11.calculate(EXAMPLE_INPUT).0);
    }

    #[test]
    fn examplep2() {
        assert_eq!("40".to_string(), Day11.calculate(EXAMPLE_INPUT).1);
    }

    #[test]
    fn test_apply_backwards() {
        let rule = Instruction::Add(40, None);
        let ranges = apply_backwards(vec![(90, 100)], &rule);
        assert_eq!(vec![(50, 60)], ranges);

        let rule = Instruction::Add(40, Some(Comparison::IfGreaterThan(200)));
        let ranges = apply_backwards(vec![(90, 100)], &rule);
        assert_eq!(vec![(90, 100)], ranges);

        let ranges = apply_backwards(vec![(60, 60)], &rule);
        assert_eq!(vec![(60, 60)], ranges);

        let ranges = apply_backwards(vec![(190, 260)], &rule);
        assert_eq!(vec![(190, 200), (201, 220)], ranges);

        let rule = Instruction::Add(40, Some(Comparison::IfSmallerThan(200)));
        let ranges = apply_backwards(vec![(190, 260)], &rule);
        assert_eq!(vec![(150, 199), (200, 260)], ranges);

        let rule = Instruction::SubAcc(100, Some(Comparison::IfGreaterThan(50)));
        let ranges = apply_backwards(vec![(10, 20)], &rule);
        assert_eq!(vec![(10, 20), (80, 90)], ranges);

        let rule = Instruction::SubAcc(100, Some(Comparison::IfSmallerThan(85)));
        let ranges = apply_backwards(vec![(10, 20)], &rule);
        assert_eq!(vec![(80, 84)], ranges);

        let rule = Instruction::SubAcc(100, None);
        let ranges = apply_backwards(vec![(10, 20)], &rule);
        assert_eq!(vec![(80, 90)], ranges);
    }

    #[test]
    fn test_overlap() {
        assert!(overlap((10, 20), (15, 25)));
        assert!(!overlap((10, 15), (21, 25)));
        assert!(overlap((10, 20), (21, 25)));
        assert!(overlap((21, 25), (10, 20)));
        assert!(overlap((10, 20), (20, 25)));
    }

    #[test]
    fn test_combine() {
        assert_eq!((10, 25), combine((10, 20), (15, 25)));
        assert_eq!((10, 25), combine((10, 20), (20, 25)));
        assert_eq!((10, 40), combine((10, 40), (20, 25)));
    }

    #[test]
    fn test_combine_ranges() {
        assert_eq!(
            vec![(10, 25), (30, 40)],
            combine_ranges(vec![(10, 20), (15, 25), (30, 40)])
        );
        assert_eq!(
            vec![(5, 60)],
            combine_ranges(vec![(10, 20), (15, 25), (30, 40), (5, 60)])
        );
    }
}
