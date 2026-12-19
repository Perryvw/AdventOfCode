mod aoc;
mod common;
mod day1;
mod day10;
//mod day11;
mod day12;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;
mod day8;
mod day9;
mod grid;
mod mutable_grid;
use std::{fs::File, io::Read};

fn main() {
    run_day(day1::Day1, 100);
    run_day(day2::Day2, 100);
    run_day(day3::Day3, 10);
    run_day(day4::Day4, 100);
    run_day(day5::Day5, 100);
    run_day(day6::Day6, 100);
    run_day(day7::Day7, 10);
    run_day(day8::Day8, 100);
    // run_day(day9::Day9, 2); // takes 60s
    //run_day(day10::Day10, 1); // takes 35s
    //run_day(day11::Day11, 10);
    run_day(day12::Day12, 10);
}

fn run_day<T: aoc::AocSolution>(answer: T, repetitions: u16) -> f64 {
    let mut data_buffer: String = String::new();
    File::open(answer.data_path())
        .unwrap()
        .read_to_string(&mut data_buffer)
        .expect("Failed to open data file");

    let (p1, p2) = answer.calculate(&data_buffer);

    let durations: Vec<std::time::Duration> = (1..repetitions)
        .map(|_| {
            let start = std::time::Instant::now();
            answer.calculate(&data_buffer);
            return start.elapsed();
        })
        .collect();

    if repetitions > 1 {
        // Ignore initial slow run for avg
        let avg_duration: f64 = durations[1..].iter().map(|d| d.as_secs_f64()).sum::<f64>()
            * 1000f64
            / (durations.len() - 1) as f64;
        let min_duration = durations.iter().min().unwrap().as_secs_f64() * 1000f64;
        let max_duration = durations.iter().max().unwrap().as_secs_f64() * 1000f64;

        println!(
            "{:15} | p1: {:18} | p2: {:18} | average duration: {:8.4}ms ({:4} repetitions)  | min: {:8.4}ms  | max: {:8.4}ms",
            answer.data_path(),
            data_if_fits(&p1),
            data_if_fits(&p2),
            avg_duration,
            repetitions,
            min_duration,
            max_duration
        );

        return avg_duration;
    } else {
        println!("{:15}", answer.data_path());
        println!("\nP1: {}", p1);
        if !p2.contains("\n") {
            println!("\nP2: {}", p2);
        } else {
            println!("\nP2:\n{}", p2);
        }

        return 0f64;
    }
}

fn data_if_fits(data: &String) -> &str {
    return if data.len() < 19 { data } else { "<too long>" };
}
