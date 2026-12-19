use std::collections::{HashSet, VecDeque};

use crate::{aoc::AocSolution, mutable_grid::MutableGrid};

pub struct Day9;

impl AocSolution for Day9 {
    fn data_path(&self) -> &str {
        "data/day9.txt"
    }

    fn calculate(&self, input: &str) -> (String, String) {
        let mut grid = MutableGrid::<char>::from_string(input);

        repair(&mut grid);

        let p1: usize = grid.iter().map(|(c, (x, y))| tile_cost(*c, x, y)).sum();

        repair_rest(&mut grid);

        let p2: usize = grid.iter().map(|(c, (x, y))| tile_cost(*c, x, y)).sum();

        return (p1.to_string(), p2.to_string());
    }
}

fn repair(grid: &mut MutableGrid<char>) {
    loop {
        let mut changed = 0;
        for y in 0..grid.height {
            for x in 0..grid.width {
                if grid.at(x, y) != Some(&'.') {
                    continue;
                }

                let options = options(x, y, grid);
                if options.len() == 1 {
                    grid.set(x, y, options[0]);
                    changed += 1;
                }
            }
        }

        if changed == 0 {
            break;
        }
    }
}

fn repair_rest(grid: &mut MutableGrid<char>) {
    while !is_complete(grid) {
        let mut changed = 0;
        for y in 0..grid.height {
            for x in 0..grid.width {
                if grid.at(x, y) != Some(&'.') {
                    continue;
                }

                let options = options(x, y, grid);
                if options.len() == 2 {
                    // Try option 1
                    grid.set(x, y, options[0]);
                    if creates_impossibility_or_cycle(grid) {
                        // If option 1 is impossible, it must be option 2
                        grid.set(x, y, options[1]);
                        changed += 1;
                    } else {
                        // try option 2:
                        grid.set(x, y, options[1]);
                        if creates_impossibility_or_cycle(grid) {
                            // if opttion 2 creates an impossibility, it must be option 1
                            grid.set(x, y, options[0]);
                            changed += 1;
                        } else {
                            // okay we don't actually know yet, restore .
                            grid.set(x, y, '.');
                        }
                    }
                }
            }
        }

        if changed == 0 {
            break;
        }

        repair(grid);
    }

    repair(grid);
}

fn is_complete(grid: &MutableGrid<char>) -> bool {
    for (c, _) in grid.iter() {
        if *c == '.' {
            return false;
        }
    }

    return true;
}

fn creates_impossibility_or_cycle(grid: &MutableGrid<char>) -> bool {
    if creates_impossibility(grid) {
        return true;
    }

    return creates_cycle(grid);
}

fn creates_impossibility(grid: &MutableGrid<char>) -> bool {
    for (c, (x, y)) in grid.iter() {
        if *c == '.' || *c == '#' {
            continue;
        }

        let options = options(x, y, grid);
        if options.len() == 0 {
            return true;
        }
    }

    return false;
}

fn creates_cycle(grid: &MutableGrid<char>) -> bool {
    // Copy grid so we can mutate
    let mut repaired_grid = grid.clone();
    // Fill in as much as we can
    repair(&mut repaired_grid);
    //let grid_str = repaired_grid.to_string();

    let mut seen_base: HashSet<(usize, usize)> = HashSet::new();

    // See if we have any cycles that are too short
    let num_hashtags = repaired_grid.iter().filter(|(c, _)| **c == '#').count();
    for (c, (x0, y0)) in repaired_grid.iter() {
        if !seen_base.insert((x0, y0)) { continue; }
        let mut seen: HashSet<(usize, usize)> = HashSet::new();
        let complete_cycle = |s: &HashSet<(usize, usize)>| s.len() == (grid.width*grid.height - num_hashtags);
        if *c == '#' || *c == '.' {
            continue;
        }
        let mut queue: VecDeque<(usize, usize)> = VecDeque::new();
        queue.push_back((x0, y0));
        while let Some((x, y)) = queue.pop_front() {
            if !seen.insert((x, y)) { continue; }
            let cell = repaired_grid.at(x, y).unwrap();
            match *cell {
                'F' => {
                    if seen.contains(&(x + 1, y)) && seen.contains(&(x, y + 1)) {
                        return !complete_cycle(&seen);
                    } else {
                        if !seen.contains(&(x + 1, y)) {
                            queue.push_back((x + 1, y));
                        }
                        if !seen.contains(&(x, y + 1)) {
                            queue.push_back((x, y + 1));
                        }
                    }
                }
                'L' => {
                    if seen.contains(&(x + 1, y)) && seen.contains(&(x, y - 1)) {
                        return !complete_cycle(&seen);
                    } else {
                        if !seen.contains(&(x + 1, y)) {
                            queue.push_back((x + 1, y));
                        }
                        if !seen.contains(&(x, y - 1)) {
                            queue.push_back((x, y - 1));
                        }
                    }
                }
                'J' => {
                    if seen.contains(&(x - 1, y)) && seen.contains(&(x, y - 1)) {
                        return !complete_cycle(&seen);
                    } else {
                        if !seen.contains(&(x - 1, y)) {
                            queue.push_back((x - 1, y));
                        }
                        if !seen.contains(&(x, y - 1)) {
                            queue.push_back((x, y - 1));
                        }
                    }
                }
                '7' => {
                    if seen.contains(&(x - 1, y)) && seen.contains(&(x, y + 1)) {
                        return !complete_cycle(&seen);
                    } else {
                        if !seen.contains(&(x - 1, y)) {
                            queue.push_back((x - 1, y));
                        }
                        if !seen.contains(&(x, y + 1)) {
                            queue.push_back((x, y + 1));
                        }
                    }
                }
                '-' => {
                    if seen.contains(&(x + 1, y)) && seen.contains(&(x - 1, y)) {
                        return !complete_cycle(&seen);
                    } else {
                        if !seen.contains(&(x + 1, y)) {
                            queue.push_back((x + 1, y));
                        }
                        if !seen.contains(&(x - 1, y)) {
                            queue.push_back((x - 1, y));
                        }
                    }
                }
                '|' => {
                    if seen.contains(&(x, y - 1)) && seen.contains(&(x, y + 1)) {
                        return !complete_cycle(&seen);
                    } else {
                        if !seen.contains(&(x, y - 1)) {
                            queue.push_back((x, y - 1));
                        }
                        if !seen.contains(&(x, y + 1)) {
                            queue.push_back((x, y + 1));
                        }
                    }
                }
                '.' => {
                    break;
                }
                _ => panic!(),
            }
        }

        for p in seen {
            seen_base.insert(p);
        }
    }

    return false;
}

fn options(x: usize, y: usize, grid: &MutableGrid<char>) -> Vec<char> {
    let mut result = Vec::new();

    if can_be_vertical(grid, x, y) {
        result.push('|');
    }
    if can_be_horizontal(grid, x, y) {
        result.push('-');
    }
    if can_be_top_left_corner(grid, x, y) {
        result.push('F');
    }
    if can_be_top_right_corner(grid, x, y) {
        result.push('7');
    }
    if can_be_bottom_right_corner(grid, x, y) {
        result.push('J');
    }
    if can_be_bottom_left_corner(grid, x, y) {
        result.push('L');
    }

    return result;
}

fn can_connect_left(grid: &MutableGrid<char>, x: usize, y: usize) -> bool {
    if x == 0 {
        return false;
    }

    let left = grid.at(x - 1, y);
    return left == Some(&'.') || left == Some(&'-') || left == Some(&'L') || left == Some(&'F');
}

fn must_connect_left(grid: &MutableGrid<char>, x: usize, y: usize) -> bool {
    if x == 0 {
        return false;
    }

    let left = grid.at(x - 1, y);
    return left == Some(&'-') || left == Some(&'L') || left == Some(&'F');
}

fn can_connect_right(grid: &MutableGrid<char>, x: usize, y: usize) -> bool {
    let right = grid.at(x + 1, y);
    return right == Some(&'.')
        || right == Some(&'-')
        || right == Some(&'J')
        || right == Some(&'7');
}

fn must_connect_right(grid: &MutableGrid<char>, x: usize, y: usize) -> bool {
    let right = grid.at(x + 1, y);
    return right == Some(&'-') || right == Some(&'J') || right == Some(&'7');
}

fn can_connect_above(grid: &MutableGrid<char>, x: usize, y: usize) -> bool {
    if y == 0 {
        return false;
    }

    let left = grid.at(x, y - 1);
    return left == Some(&'.') || left == Some(&'|') || left == Some(&'F') || left == Some(&'7');
}

fn must_connect_above(grid: &MutableGrid<char>, x: usize, y: usize) -> bool {
    if y == 0 {
        return false;
    }

    let left = grid.at(x, y - 1);
    return left == Some(&'|') || left == Some(&'F') || left == Some(&'7');
}

fn can_connect_below(grid: &MutableGrid<char>, x: usize, y: usize) -> bool {
    let left = grid.at(x, y + 1);
    return left == Some(&'.') || left == Some(&'|') || left == Some(&'L') || left == Some(&'J');
}

fn must_connect_below(grid: &MutableGrid<char>, x: usize, y: usize) -> bool {
    let left = grid.at(x, y + 1);
    return left == Some(&'|') || left == Some(&'L') || left == Some(&'J');
}

fn can_be_top_left_corner(grid: &MutableGrid<char>, x: usize, y: usize) -> bool {
    (can_connect_below(grid, x, y) && can_connect_right(grid, x, y))
        && (!must_connect_above(grid, x, y) && !must_connect_left(grid, x, y))
}

fn can_be_top_right_corner(grid: &MutableGrid<char>, x: usize, y: usize) -> bool {
    (can_connect_below(grid, x, y) && can_connect_left(grid, x, y))
        && (!must_connect_above(grid, x, y) && !must_connect_right(grid, x, y))
}

fn can_be_bottom_right_corner(grid: &MutableGrid<char>, x: usize, y: usize) -> bool {
    (can_connect_above(grid, x, y) && can_connect_left(grid, x, y))
        && (!must_connect_below(grid, x, y) && !must_connect_right(grid, x, y))
}

fn can_be_bottom_left_corner(grid: &MutableGrid<char>, x: usize, y: usize) -> bool {
    (can_connect_above(grid, x, y) && can_connect_right(grid, x, y))
        && (!must_connect_below(grid, x, y) && !must_connect_left(grid, x, y))
}

fn can_be_vertical(grid: &MutableGrid<char>, x: usize, y: usize) -> bool {
    (can_connect_above(grid, x, y) && can_connect_below(grid, x, y))
        && (!must_connect_left(grid, x, y) && !must_connect_right(grid, x, y))
}

fn can_be_horizontal(grid: &MutableGrid<char>, x: usize, y: usize) -> bool {
    (can_connect_left(grid, x, y) && can_connect_right(grid, x, y))
        && (!must_connect_above(grid, x, y) && !must_connect_below(grid, x, y))
}

fn tile_cost(c: char, x: usize, y: usize) -> usize {
    let position_factor = 1 + y + 1000 * x;
    return trace_cost(c) * position_factor;
}

fn trace_cost(c: char) -> usize {
    match c {
        '#' => 0,
        '.' => 0,
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => panic!("uknown trace {}", c),
    }
}

#[cfg(test)]
mod p1tests {
    use crate::{
        aoc::AocSolution,
        day9::{Day9, repair},
        mutable_grid::MutableGrid,
    };

    #[test]
    fn example1() {
        let inp = "F-7
|#|
L-J"
        .to_string();
        assert_eq!("50104".to_string(), Day9.calculate(&inp).0);
    }

    #[test]
    fn example2() {
        let inp = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
.........."
            .to_string();
        assert_eq!("1853455".to_string(), Day9.calculate(&inp).0);
    }

    #[test]
    fn test_repair() {
        let mut grid = MutableGrid::<char>::from_string(
            "...#..
......
F...F.
L..7..
......
...#..",
        );
        repair(&mut grid);

        assert_eq!(
            grid.to_string(),
            "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ
"
            .to_string()
        );
    }

    #[test]
    fn test_repair2() {
        let mut grid = MutableGrid::<char>::from_string(
            "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........",
        );
        repair(&mut grid);

        assert_eq!(
            grid.to_string(),
            "F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J
"
            .to_string()
        );
    }
}

#[cfg(test)]
mod p2tests {
    use crate::{
        day9::{repair, repair_rest},
        mutable_grid::MutableGrid,
    };

    #[test]
    fn test_repair() {
        let mut grid = MutableGrid::<char>::from_string(
            "...#..
......
F...F.
L..7..
......
...#..",
        );
        repair(&mut grid);
        repair_rest(&mut grid);

        assert_eq!(
            grid.to_string(),
            "F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ
"
            .to_string()
        );
    }

    #[test]
    fn test_repair2() {
        let mut grid = MutableGrid::<char>::from_string(
            "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........",
        );
        repair(&mut grid);
        repair_rest(&mut grid);

        assert_eq!(
            grid.to_string(),
            "F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J
"
            .to_string()
        );
    }
}
