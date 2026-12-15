use crate::aoc::AocSolution;

pub struct Day4;

impl AocSolution for Day4 {

    fn data_path(&self) -> &str { "data/day4.txt" }

    fn calculate(&self, input: &str) -> (String, String) {

        let p1: usize = input
            .lines()
            .map(min_instructions)
            .sum();

        let mut p2_inp = String::from(input);
        p2_inp.retain(|c| !c.is_whitespace());
        let p2 = min_instructions(&p2_inp);

        return (p1.to_string(), p2.to_string());
    }
}

fn min_instructions(str: &str) -> usize {
    let total_len = str.len();

    for n in 1..total_len {
        let pattern = &str.as_bytes()[0..n];
        let rest = &str.as_bytes()[n..];
        if matches_pattern(rest, pattern)
        {
            return pattern.len();
        }
    }

    return total_len;
}

fn matches_pattern(str: &[u8], pattern: &[u8]) -> bool {
    let mut pattern = pattern.to_vec();
    for i in 0..str.len() {
        let pattern_index = i % pattern.len();
        if str[i] == pattern[pattern_index] {
            continue;
        } else if pattern[pattern_index] == ('?' as u8) {
            pattern[pattern_index] = str[i];
            continue;
        } else if str[i] == ('?' as u8) {
            continue;
        } else {
            return false;
        }
    }
    return true;
}

#[cfg(test)]
mod p1tests {
    use crate::day4::min_instructions;

    #[test]
    fn example1() {
        assert_eq!(5, min_instructions("o??v???y"));
    }
}

#[cfg(test)]
mod p2tests {
    use crate::day4::min_instructions;

    #[test]
    fn example1() {
        assert_eq!(16, min_instructions("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"));
    }
}
