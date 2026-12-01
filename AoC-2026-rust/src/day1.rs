use std::collections::HashMap;

use crate::aoc::AocSolution;
use itertools::Itertools;

pub struct Day1;

impl AocSolution for Day1 {
    
    fn data_path(&self) -> &str { "data/day1.txt" }

    fn calculate(&self, input: &String) -> (String, String) {
        let nums: Vec<i32> = input
            .lines()
            .map(|line| line.parse::<i32>().unwrap())
            .collect();

        let groups: HashMap<i32, Vec<i32>> = nums
            .into_iter()
            .into_grouping_map_by(|&n| n)
            .collect();

        #[derive(Clone)]
        struct Occurrences {
            num: i32,
            count: usize,
        }

        let number_ocurrences: Vec<Occurrences> = groups
            .into_iter()
            .map(|(num, nums)| Occurrences {
                num: num,
                count: nums.len(),
            })
            .collect();

        let p1: i32 = number_ocurrences
            .iter()
            .sorted_by(|a, b| Ord::cmp(&b.count, &a.count))
            .take(3)
            .map(|n| n.num)
            .product();

        let p2: i32 = number_ocurrences
            .iter()
            .sorted_by(|a, b| Ord::cmp(&a.count, &b.count))
            .take(3)
            .map(|n| n.num)
            .product();        

        return (p1.to_string(), p2.to_string());
    }
}

#[cfg(test)]
mod tests {
    use crate::{aoc::AocSolution, day1::Day1};

    #[test]
    fn example1() {
        let inp = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"
        .to_string();
        assert_eq!(("186276".to_string(), "193050".to_string()), Day1.calculate(&inp));
    }
}
