use crate::aoc::AocSolution;

pub struct Day1;

impl AocSolution for Day1 {

    fn data_path(&self) -> &str { "data/day1.txt" }

    fn calculate(&self, input: &String) -> (String, String) {

        let nums: Vec<i32> = input
            .lines()
            .map(|line| line.parse::<i32>().unwrap())
            .collect();

        let p1 = nums
            .into_iter()
            .sum::<i32>();

        return (p1.to_string(), "".to_string());
    }
}