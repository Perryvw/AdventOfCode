use std::collections::HashMap;

use crate::aoc::AocSolution;

pub struct Day2;

impl AocSolution for Day2 {
    fn data_path(&self) -> &str {
        "data/day2.txt"
    }

    fn calculate(&self, input: &String) -> (String, String) {
        let pattern = "roygbv";

        // p1
        let mut pos = 'r';
        let mut p1 = 0;

        for c in input.chars() {
            if c == pos {
                p1 += 6;
            } else {
                let destination: i32 = pattern.find(c).unwrap() as i32;
                let current: i32 = pattern.find(pos).unwrap() as i32;
                p1 += (destination - current).rem_euclid(6);
            }
            pos = c;
        }

        // p2
        let char_counts = input.chars()
            .fold(HashMap::new(), |mut map, c| {
                *map.entry(c).or_insert(0) += 1;
                map
            });

        let mut last_index = 0;
        let mut p2: u32 = 0;

        for (i, c) in "rvbgyo".chars().enumerate() {
            let count = *char_counts.get(&c).unwrap_or(&0);
            if count > 0 {
                p2 += (count - 1) * 6;
                p2 += 6 - (i - last_index) as u32;
                last_index = i;
            }
        }

        return (p1.to_string(), p2.to_string());
    }
}

#[cfg(test)]
mod tests {
    use crate::{aoc::AocSolution, day2::Day2};

    #[test]
    fn example1() {
        let inp = "roygbv".to_string();
        assert_eq!("11", Day2.calculate(&inp).0);
    }

    #[test]
    fn example2() {
        let inp = "vbgyor".to_string();
        assert_eq!("30", Day2.calculate(&inp).0);
    }

    #[test]
    fn example3() {
        let inp = "vvvvvv".to_string();
        assert_eq!("35", Day2.calculate(&inp).0);
    }

    #[test]
    fn example1p2() {
        let inp = "rybryb".to_string();
        assert_eq!("32", Day2.calculate(&inp).1);
    }

    #[test]
    fn example2p2() {
        let inp = "vrvbvg".to_string();
        assert_eq!("33", Day2.calculate(&inp).1);
    }

    #[test]
    fn example2p3() {
        let inp = "groovyyoyo".to_string();
        assert_eq!("55", Day2.calculate(&inp).1);
    }

    #[test]
    fn example2p4() {
        let inp = "roygbvroygbvroygbv".to_string();
        assert_eq!("103", Day2.calculate(&inp).1);
    }
}
