use crate::aoc::AocSolution;

pub struct Day8;

impl AocSolution for Day8 {
    fn data_path(&self) -> &str {
        "data/day1.txt"
    }

    fn calculate(&self, input: &String) -> (String, String) {
        let p1 = password("cnksbfmp", 1315, 16);
        let p2 = password("cnksbfmp", 1315 + 100000000000000, 16);

        return (p1.to_string(), p2.to_string());
    }
}

fn password(seed: &str, offset: usize, length: usize) -> String {
    let mut str = String::new();
    for n in offset..(offset + length) {
        str.push(get_nth_value(n, seed));
    }
    return str;
}

// 1 2 3 4 5 6   7   8   9   10  11  12  13  14  15  16
///1 2 3 4 5 (1) (3) (2) (5) (4) (3) (7) (6) (5) (4)
///
/// total length = seed.len() + n*(n+1)/2
/// repetitions: 0 = n*n + n - 2* (total - seed.len())
/// n = -1 +- sqrt(1+8* (total - seed.len()) ) / 2

fn get_nth_value(n: usize, seed: &str) -> char {
    if n <= seed.len() {
        return seed.chars().skip(n - 1).next().unwrap();
    }

    let mut repetitions = ((1 + 8 * (n - seed.len())).isqrt() - 1) / 2;
    // Deal with the rest value
    if repetitions * (repetitions + 1) / 2 + seed.len() < n {
        repetitions += 1;
    }
    let start_of_repetition = (repetitions * (repetitions - 1)) / 2 + seed.len() + 1;
    let offset = n - start_of_repetition;

    let value_at_start_of_repetition = repetitions * 2 - 1;

    return get_nth_value(value_at_start_of_repetition - offset, seed);
}

#[cfg(test)]
mod tests {
    use crate::day8::password;

    #[test]
    fn test_password() {
        assert_eq!("dceacbed".to_string(), password("abcde", 60, 8));
        assert_eq!("edebcaac".to_string(), password("abcde", 60 + 100000000000000, 8));
    }
}
