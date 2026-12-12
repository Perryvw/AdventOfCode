use std::{
    cmp::Ordering,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
};

use crate::{aoc::AocSolution, grid::Grid};

pub struct Day10;

impl AocSolution for Day10 {
    fn data_path(&self) -> &str {
        "data/day10.txt"
    }

    fn calculate(&self, input: &String) -> (String, String) {
        let grids: Vec<Grid> = input.split("\n\n").map(Grid::from_string).collect();

        let map_robot_goals: Vec<Vec<(RobotPos, usize)>> = grids.iter().map(route_robots).collect();

        let p1: usize = map_robot_goals
            .iter()
            .map(|map| map.iter().map(|(_, distance)| distance).sum::<usize>())
            .product();

        let mut p2: usize = 1;
        for (i, grid) in grids.iter().enumerate() {
            let robot_goals: RobotsPos = map_robot_goals[i]
                .iter()
                .map(|(pos, _)| pos.clone())
                .collect();
            p2 *= route_robots_broadcast(grid, &robot_goals);
        }

        return (p1.to_string(), p2.to_string());
    }
}

fn route_robots(grid: &Grid) -> Vec<(RobotPos, usize)> {
    find_robots(grid)
        .into_iter()
        .map(|robot_pos| find_path_to_shelter(robot_pos, grid))
        .collect()
}

fn find_path_to_shelter(from: RobotPos, grid: &Grid) -> (RobotPos, usize) {
    let mut queue: VecDeque<(RobotPos, usize)> = VecDeque::new();
    queue.push_back((from, 0));

    let mut seen: HashSet<RobotPos> = HashSet::new();

    while let Some(((x, y), dist)) = queue.pop_front() {
        for (nx, ny) in grid.neighbours(x, y) {
            if let Some(grid_val) = grid.at(nx, ny) {
                if grid_val == 'S' {
                    return ((nx, ny), dist + 1);
                } else if grid_val == '.' {
                    if !seen.contains(&(nx, ny)) {
                        seen.insert((nx, ny));
                        queue.push_back(((nx, ny), dist + 1));
                    }
                }
            }
        }
    }

    unreachable!();
}

type RobotPos = (usize, usize);
type RobotsPos = Vec<RobotPos>;
#[derive(Eq, PartialEq)]
struct SearchState {
    pos: RobotsPos,
    dist: usize,
    distance_from_target: usize,
}

impl Ord for SearchState {
    fn cmp(&self, other: &Self) -> Ordering {
        (other.distance_from_target + other.dist).cmp(&(self.distance_from_target + self.dist))
    }
}

impl PartialOrd for SearchState {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn route_robots_broadcast(grid: &Grid, goals: &RobotsPos) -> usize {
    let initial_position = find_robots(grid);
    let mut queue: BinaryHeap<SearchState> = BinaryHeap::new();
    queue.push(SearchState {
        pos: initial_position.clone(),
        dist: 0,
        distance_from_target: dist_to_goal(&initial_position, goals),
    });

    let mut seen: HashMap<RobotsPos, usize> = HashMap::new();

    while let Some(state) = queue.pop() {
        if all_robots_in_shelter(&state.pos, grid) {
            return state.dist;
        }
        for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            let new_pos: RobotsPos = state
                .pos
                .iter()
                .map(|p| try_move(*p, dx, dy, grid, &state.pos))
                .collect();

            if let Some(cached_dist) = seen.get(&new_pos) {
                if (state.dist + 1) < *cached_dist {
                    seen.insert(new_pos.clone(), state.dist + 1);
                    let distance_to_go = dist_to_goal(&new_pos, goals);
                    queue.push(SearchState {
                        pos: new_pos,
                        dist: state.dist + 1,
                        distance_from_target: distance_to_go,
                    });
                }
            } else {
                seen.insert(new_pos.clone(), state.dist + 1);
                let distance_to_go = dist_to_goal(&new_pos, goals);
                queue.push(SearchState {
                    pos: new_pos,
                    dist: state.dist + 1,
                    distance_from_target: distance_to_go,
                });
            }
        }
    }

    unreachable!();
}

fn try_move(pos: RobotPos, dx: isize, dy: isize, grid: &Grid, all_robots: &RobotsPos) -> RobotPos {
    let new_x = pos.0.checked_add_signed(dx).unwrap();
    let new_y = pos.1.checked_add_signed(dy).unwrap();
    if let Some(c) = grid.at(new_x, new_y) {
        if c != '#'
            && !all_robots
                .iter()
                .any(|(rx, ry)| *rx == new_x && *ry == new_y)
        {
            return (
                pos.0.checked_add_signed(dx).unwrap(),
                pos.1.checked_add_signed(dy).unwrap(),
            );
        }
    }

    return pos;
}

fn dist_to_goal(pos: &RobotsPos, goals: &RobotsPos) -> usize {
    assert!(pos.len() == goals.len());
    pos.iter()
        .enumerate()
        .map(|(i, pos)| pos.0.abs_diff(goals[i].0) + pos.1.abs_diff(goals[i].1))
        .max()
        .unwrap()
}

fn all_robots_in_shelter(pos: &RobotsPos, grid: &Grid) -> bool {
    return pos.iter().all(|(x, y)| grid.at(*x, *y) == Some('S'));
}

fn find_robots(grid: &Grid) -> RobotsPos {
    let mut result = Vec::new();

    for (c, p) in grid.iter() {
        if c == '@' {
            result.push(p);
        }
    }

    return result;
}

#[cfg(test)]
mod p1tests {
    use crate::{day10::route_robots, grid::Grid};

    #[test]
    fn example1() {
        let grid = Grid::from_string(
            "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################",
        );
        assert_eq!(
            28,
            route_robots(&grid)
                .iter()
                .map(|(_, dist)| dist)
                .sum::<usize>()
        );
    }

    #[test]
    fn example2() {
        let grid = Grid::from_string(
            "#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################",
        );
        assert_eq!(
            36,
            route_robots(&grid)
                .iter()
                .map(|(_, dist)| dist)
                .sum::<usize>()
        );
    }

    #[test]
    fn example3() {
        let grid = Grid::from_string(
            "#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################",
        );
        assert_eq!(
            48,
            route_robots(&grid)
                .iter()
                .map(|(_, dist)| dist)
                .sum::<usize>()
        );
    }
}

#[cfg(test)]
mod p2tests {
    use crate::{
        day10::{route_robots, route_robots_broadcast},
        grid::Grid,
    };

    #[test]
    fn example1() {
        let grid = Grid::from_string(
            "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################",
        );
        let p1 = route_robots(&grid);
        let goals = p1.iter().map(|(pos, _)| pos.clone()).collect();
        assert_eq!(21, route_robots_broadcast(&grid, &goals));
    }

    #[test]
    fn example2() {
        let grid = Grid::from_string(
            "#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################",
        );
        let p1 = route_robots(&grid);
        let goals = p1.iter().map(|(pos, _)| pos.clone()).collect();
        assert_eq!(16, route_robots_broadcast(&grid, &goals));
    }

    #[test]
    fn example3() {
        let grid = Grid::from_string(
            "#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################",
        );
        let p1 = route_robots(&grid);
        let goals = p1.iter().map(|(pos, _)| pos.clone()).collect();
        assert_eq!(34, route_robots_broadcast(&grid, &goals));
    }
}
