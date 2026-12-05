use std::collections::HashSet;

use crate::aoc::AocSolution;

pub struct Day5;

enum MicrowaveButton {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

impl AocSolution for Day5 {
    fn data_path(&self) -> &str {
        "data/day1.txt"
    }

    fn calculate(&self, _: &String) -> (String, String) {
        // input: [*7] [*9] [bksp] [0->9] [/3] [1->9] [oct] [3] [5]
        let buttons = [
            MicrowaveButton::Multiply(7),
            MicrowaveButton::Multiply(9),
            MicrowaveButton::Backspace,
            MicrowaveButton::Replace(0, 9),
            MicrowaveButton::Divide(3),
            MicrowaveButton::Replace(1, 9),
            MicrowaveButton::Octal,
            MicrowaveButton::Append(3),
            MicrowaveButton::Append(5),
        ];

        let mut nums = HashSet::new();
        num_reachable_with_presses(0, 3, &buttons, &mut nums);
        let p1: usize = nums.iter().sum();

        let mut nums2 = HashSet::new();
        all_reachable(0, &buttons, &mut nums2);
        let p2: usize = nums2.iter().sum(); 

        return (p1.to_string(), p2.to_string());
    }
}

fn num_reachable_with_presses(
    from: usize,
    presses_left: usize,
    buttons: &[MicrowaveButton],
    seen: &mut HashSet<usize>,
) {
    if presses_left == 0 {
        return;
    }

    for button in buttons {
        let new_num = apply_button(from, button);
        seen.insert(new_num);
        num_reachable_with_presses(new_num, presses_left - 1, buttons, seen);
    }
}

fn all_reachable(from: usize, buttons: &[MicrowaveButton], seen: &mut HashSet<usize>) {
    for button in buttons {
        let new_num = apply_button(from, button);
        if new_num <= 9999 && !seen.contains(&new_num) {
            seen.insert(new_num);
            all_reachable(new_num, buttons, seen);
        }
    }
}

fn apply_button(from: usize, button: &MicrowaveButton) -> usize {
    match button {
        MicrowaveButton::Append(app) => from * 10 + app,
        MicrowaveButton::Multiply(f) => from * f,
        MicrowaveButton::Divide(d) => from / d,
        MicrowaveButton::Replace(a, b) => replace(from, *a, *b),
        MicrowaveButton::Octal => octal(from),
        MicrowaveButton::Backspace => from / 10,
    }
}

fn octal(mut from: usize) -> usize {
    let mut result = 0;
    let base = 8;
    let mut tens = 1;
    while from > 0 {
        result += tens * (from % base);
        from /= base;
        tens *= 10;
    }
    return result;
}

fn replace(mut n: usize, from: usize, to: usize) -> usize {
    let mut result = 0;
    let mut tens = 1;
    loop {
        let digit = n % 10;
        if digit == from {
            result += tens * to;
        } else {
            result += tens * digit;
        }
        n /= 10;
        tens *= 10;

        if n == 0 {
            break;
        }
    }
    return result;
}

#[cfg(test)]
mod p1tests {
    use std::collections::HashSet;

    use crate::day5;
    use crate::day5::{MicrowaveButton, num_reachable_with_presses};

    #[test]
    fn example1() {
        let buttons = [
            MicrowaveButton::Append(9),
            MicrowaveButton::Multiply(9),
            MicrowaveButton::Divide(2),
            MicrowaveButton::Replace(1, 9),
            MicrowaveButton::Octal,
            MicrowaveButton::Backspace,
        ];
        let mut nums = HashSet::new();
        num_reachable_with_presses(0, 3, &buttons, &mut nums);
        assert_eq!(4268, nums.iter().sum::<usize>());
    }

    #[test]
    fn test_octal() {
        assert_eq!(173, day5::octal(123));
        assert_eq!(255, day5::octal(173));
    }

    #[test]
    fn test_replace() {
        assert_eq!(12641264, day5::replace(12341234, 3, 6));
        assert_eq!(2, day5::replace(8, 8, 2));
        assert_eq!(8, day5::replace(0, 0, 8));
        assert_eq!(212, day5::replace(818, 8, 2));
    }
}

#[cfg(test)]
mod p2tests {
    use std::collections::HashSet;

    use crate::day5::{MicrowaveButton, all_reachable};

    #[test]
    fn example1() {
        let buttons = [
            MicrowaveButton::Append(9),
            MicrowaveButton::Multiply(9),
            MicrowaveButton::Divide(2),
            MicrowaveButton::Replace(1, 9),
            MicrowaveButton::Octal,
            MicrowaveButton::Backspace,
        ];
        let mut nums = HashSet::new();
        all_reachable(0, &buttons, &mut nums);
        assert_eq!(35332647, nums.iter().sum::<usize>());
    }
}
