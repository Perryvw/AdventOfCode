use std::collections::{HashMap, HashSet, VecDeque};

use itertools::Itertools;

use crate::{aoc::AocSolution, common::Point};

pub struct Day6;

type NodeId = usize;
type AdjacencyList = HashMap<NodeId, HashSet<NodeId>>;

impl AocSolution for Day6 {
    fn data_path(&self) -> &str {
        "data/day6.txt"
    }

    fn calculate(&self, input: &String) -> (String, String) {
        let adjacency_list = parse_adjacency_list(input);

        let p1 = calc_p1(&adjacency_list);

        let p2 = calc_p2(
            2026,
            &adjacency_list,
            Point { x: 47, y: 30 },
            Point { x: 29, y: 59 },
            Point { x: 56, y: 35 },
        );

        return (p1.to_string(), format!("{},{}", p2.x, p2.y));
    }
}

fn calc_p1(adjacency_list: &AdjacencyList) -> NodeId {
    let corners: Vec<&NodeId> = adjacency_list
        .iter()
        .filter(|node| node.1.len() == 2)
        .map(|node| node.0)
        .collect();

    let distances_from_corner_1 = distances_from_node(*corners[0], &adjacency_list);
    let distances_from_corner_2 = distances_from_node(*corners[1], &adjacency_list);

    let middle: Vec<(&NodeId, &usize, &usize)> = distances_from_corner_1
        .iter()
        .map(|kvp1| (kvp1.0, kvp1.1, distances_from_corner_2.get(kvp1.0).unwrap()))
        .filter(|(_node, dist1, dist2)| dist1 == dist2)
        .sorted_by(|node1, node2| Ord::cmp(node2.1, node1.1))
        .collect();

    return *middle[middle.len() / 2].0;
}

fn distances_from_node(node: NodeId, adjacency_list: &AdjacencyList) -> HashMap<NodeId, usize> {
    let mut result: HashMap<NodeId, usize> = HashMap::new();
    result.insert(node, 0);

    struct SearchState {
        node: NodeId,
        dist: usize,
    }
    let mut queue: VecDeque<SearchState> = VecDeque::new();
    queue.push_back(SearchState { node, dist: 0 });

    while !queue.is_empty() {
        let front = queue.pop_front().unwrap();
        for neighbour in adjacency_list.get(&front.node).unwrap() {
            if result.contains_key(neighbour) {
                continue;
            }
            result.insert(*neighbour, front.dist + 1);
            queue.push_back(SearchState {
                node: *neighbour,
                dist: front.dist + 1,
            });
        }
    }

    return result;
}

fn parse_adjacency_list(input: &str) -> AdjacencyList {
    let mut adjacency_list: AdjacencyList = HashMap::new();

    for line in input.lines() {
        let dash = line.find('-').unwrap();
        let from: usize = line[..dash].parse().unwrap();

        for to_str in line[dash + 1..].split(',') {
            let to: usize = to_str.parse().unwrap();

            adjacency_list.entry(from).or_default().insert(to);
            adjacency_list.entry(to).or_default().insert(from);
        }
    }

    return adjacency_list;
}

fn calc_p2(
    node_to_find: NodeId,
    adjacency_list: &AdjacencyList,
    coord1: Point,
    coord2: Point,
    coord3: Point,
) -> Point {
    let distances_1 = distances_from_node(1, adjacency_list);
    let distances_2 = distances_from_node(2, adjacency_list);
    let distances_3 = distances_from_node(3, adjacency_list);

    let d1 = *distances_1.get(&node_to_find).unwrap();
    let d2 = *distances_2.get(&node_to_find).unwrap();
    let d3 = *distances_3.get(&node_to_find).unwrap();

    for dx in 0..d1 {
        let dy = d1 - dx;

        // Four options:
        let mut point = Point {
            x: coord1.x + dx,
            y: coord1.y + dy,
        };
        if dist(&point, &coord2) == d2 && dist(&point, &coord3) == d3 {
            return point;
        }
        point = Point {
            x: coord1.x - dx,
            y: coord1.y + dy,
        };
        if dist(&point, &coord2) == d2 && dist(&point, &coord3) == d3 {
            return point;
        }
        point = Point {
            x: coord1.x + dx,
            y: coord1.y - dy,
        };
        if dist(&point, &coord2) == d2 && dist(&point, &coord3) == d3 {
            return point;
        }
        point = Point {
            x: coord1.x - dx,
            y: coord1.y - dy,
        };
        if dist(&point, &coord2) == d2 && dist(&point, &coord3) == d3 {
            return point;
        }
    }

    panic!("expected to find something");
}

fn dist(c1: &Point, c2: &Point) -> usize {
    return usize::abs_diff(c1.x, c2.x) + usize::abs_diff(c1.y, c2.y);
}

#[cfg(test)]
mod p1tests {
    use crate::day6::{calc_p1, parse_adjacency_list};

    #[test]
    fn example1() {
        let inp = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"
        .to_string();
        let adjacency_list = parse_adjacency_list(&inp);
        assert_eq!(6, calc_p1(&adjacency_list));
    }
}

#[cfg(test)]
mod p2tests {
    use crate::{
        common::Point,
        day6::{calc_p2, parse_adjacency_list},
    };

    #[test]
    fn example1() {
        let inp = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"
        .to_string();
        let adjacency_list = parse_adjacency_list(&inp);
        assert_eq!(
            Point { x: 12, y: 22 },
            calc_p2(
                7,
                &adjacency_list,
                Point { x: 11, y: 20 },
                Point { x: 10, y: 22 },
                Point { x: 12, y: 20 }
            )
        );
    }
}
