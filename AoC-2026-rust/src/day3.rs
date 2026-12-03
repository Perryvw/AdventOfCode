use crate::aoc::AocSolution;

use crate::grid::Grid;

pub struct Day3;

impl AocSolution for Day3 {
    fn data_path(&self) -> &str {
        "data/day3.txt"
    }

    fn calculate(&self, input: &String) -> (String, String) {
        let grid = Grid::from_string(input);

        // P1
        let mut p1 = 0;

        for (c, (x, y)) in grid.iter() {
            if c == '#' {
                for offset in 1..usize::min(grid.width - x, grid.height - y) {
                    if grid.at(x + offset, y) == Some('#')
                        && grid.at(x, y + offset) == Some('#')
                        && grid.at(x + offset, y + offset) == Some('#')
                    {
                        p1 += 1;
                    }
                }
            }
        }

        // P2
        let mut p2 = 0;

        for (c, (x_top_left, y_top_left)) in grid.iter() {
            if c == '#' {
                for x_top_right in (x_top_left + 1)..grid.width {
                    for y_top_right in (y_top_left)..grid.height {
                        if grid.at(x_top_right, y_top_right) != Some('#') {
                            continue;
                        }

                        let dx = x_top_right - x_top_left;
                        let dy = y_top_right - y_top_left;

                        if dy > x_top_left {
                            continue;
                        } // would cause the subtraction to be negative and overflow

                        let x_bottom_left = x_top_left - dy;
                        let y_bottom_left = y_top_left + dx;

                        if grid.at(x_bottom_left, y_bottom_left) != Some('#') {
                            continue;
                        }

                        let x_bottom_right = x_bottom_left + dx;
                        let y_bottom_right = y_bottom_left + dy;

                        if grid.at(x_bottom_right, y_bottom_right) != Some('#') {
                            continue;
                        }
                        p2 += 1;
                    }
                }
            }
        }

        return (p1.to_string(), p2.to_string());
    }
}

#[cfg(test)]
mod p1tests {
    use crate::{aoc::AocSolution, day3::Day3};

    #[test]
    fn example1() {
        let inp = "#.###
.##.#
##.##
.#.#.
.##.#"
            .to_string();
        assert_eq!(1.to_string(), Day3.calculate(&inp).0);
    }

    #[test]
    fn example2() {
        let inp = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#"
            .to_string();
        assert_eq!(2.to_string(), Day3.calculate(&inp).0);
    }

    #[test]
    fn example3() {
        let inp = "#.#.#
.....
#.#.#
.....
#.#.#"
            .to_string();
        assert_eq!(5.to_string(), Day3.calculate(&inp).0);
    }

    #[test]
    fn example4() {
        let inp = "#####
#####
#####
#####
#####"
            .to_string();
        assert_eq!(30.to_string(), Day3.calculate(&inp).0);
    }
}

#[cfg(test)]
mod p2tests {
    use crate::{aoc::AocSolution, day3::Day3};

    #[test]
    fn example1() {
        let inp = "#...#
.....
.....
.....
#...#"
            .to_string();
        assert_eq!(1.to_string(), Day3.calculate(&inp).1);
    }

    #[test]
    fn example2() {
        let inp = ".#...
....#
.....
#....
...#."
            .to_string();
        assert_eq!(1.to_string(), Day3.calculate(&inp).1);
    }

    #[test]
    fn example3() {
        let inp = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"
            .to_string();
        assert_eq!(6.to_string(), Day3.calculate(&inp).1);
    }

    #[test]
    fn example4() {
        let inp = "#.###
.##.#
##.##
.#.#.
.##.#"
            .to_string();
        assert_eq!(5.to_string(), Day3.calculate(&inp).1);
    }

    #[test]
    fn example5() {
        let inp = "#######
#######
#######
#######
#######
#######
#######"
            .to_string();
        assert_eq!(196.to_string(), Day3.calculate(&inp).1);
    }
}
