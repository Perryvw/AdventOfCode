use std::collections::{HashMap, HashSet, VecDeque};

use crate::{aoc::AocSolution, grid::Grid};

pub struct Day12;

type Pos = (usize, usize);

struct Room<'a> {
    name: char,
    recursive: Grid<'a>,
    mundane: Grid<'a>,
}

#[derive(PartialEq, Eq, Hash, Copy, Clone)]
enum Direction {
    Up,
    Left,
    Right,
    Down,
}

impl Direction {
    fn opposite(&self) -> Direction {
        match self {
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
            Direction::Up => Direction::Down,
        }
    }
}

type RoomId = char;
type RoomInfo = HashMap<Direction, HashMap<Direction, usize>>;
type RoomsInfo = HashMap<RoomId, RoomInfo>;
type RecursiveRoomInfo = HashMap<u8, RoomsInfo>;

impl AocSolution for Day12 {
    fn data_path(&self) -> &str {
        "data/day12.txt"
    }

    fn calculate(&self, input: &str) -> (String, String) {
        let rooms: Vec<Room> = input.split("\n\n\n").map(parse_room).collect();

        let room_info: HashMap<RoomId, RoomInfo> = rooms
            .iter()
            .map(|room| (room.name, path_mundane(&room)))
            .collect();

        let mut recursive_info = RecursiveRoomInfo::new();
        recursive_info.insert(0, room_info);

        const LAST_LEVEL: u8 = 9;

        for l in 1..=LAST_LEVEL {
            let mut next_level = RoomsInfo::new();
            for room in rooms.iter() {
                next_level.insert(
                    room.name,
                    path_using_previous_level(&room, recursive_info.get(&(l - 1)).unwrap()),
                );
            }
            recursive_info.insert(l, next_level);
        }

        let root_paths = recursive_info.get(&LAST_LEVEL).unwrap().get(&'T').unwrap();
        let p1 = root_paths
            .get(&Direction::Left)
            .unwrap()
            .get(&Direction::Right)
            .unwrap();

        return (p1.to_string(), "".to_string());
    }
}

fn path_using_previous_level(room: &Room, previous_level: &RoomsInfo) -> RoomInfo {
    let mut result = RoomInfo::new();

    let mut find_paths_from = |from_direction| {
        let starting_pos = match from_direction {
            Direction::Down => (room.recursive.width / 2, room.recursive.height - 1),
            Direction::Left => (0, room.recursive.height / 2),
            Direction::Right => (room.recursive.width - 1, room.recursive.height / 2),
            Direction::Up => (room.recursive.width / 2, 0),
        };
        let mut seen: HashSet<(usize, usize)> = HashSet::new();
        seen.insert(starting_pos);
        let mut queue: VecDeque<((usize, usize), Direction, usize)> = VecDeque::new();
        queue.push_back((starting_pos, from_direction, 0));

        let mut dir_result: HashMap<Direction, usize> = HashMap::new();

        while let Some(((x, y), direction, dist)) = queue.pop_front() {
            let child_room = previous_level
                .get(&room.recursive.at(x, y).unwrap())
                .unwrap();
            for (next_direction, sub_distance) in child_room.get(&direction).unwrap() {
                if *next_direction != from_direction {
                    if *next_direction == Direction::Right && x == room.recursive.width - 1 {
                        dir_result.insert(*next_direction, dist + sub_distance);
                    } else if *next_direction == Direction::Left && x == 0 {
                        dir_result.insert(*next_direction, dist + sub_distance);
                    } else if *next_direction == Direction::Up && y == 0 {
                        dir_result.insert(*next_direction, dist + sub_distance);
                    } else if *next_direction == Direction::Down && y == room.recursive.height - 1 {
                        dir_result.insert(*next_direction, dist + sub_distance);
                    }
                }

                let next_pos_opt = match next_direction {
                    Direction::Up => {
                        if y > 0 {
                            Some((x, y - 1))
                        } else {
                            None
                        }
                    }
                    Direction::Down => {
                        if y < room.recursive.height - 1 {
                            Some((x, y + 1))
                        } else {
                            None
                        }
                    }
                    Direction::Left => {
                        if x > 0 {
                            Some((x - 1, y))
                        } else {
                            None
                        }
                    }
                    Direction::Right => {
                        if x < room.recursive.width - 1 {
                            Some((x + 1, y))
                        } else {
                            None
                        }
                    }
                };
                if let Some(next_pos) = next_pos_opt
                    && !seen.contains(&next_pos)
                {
                    seen.insert(next_pos);
                    queue.push_back((next_pos, next_direction.opposite(), dist + sub_distance + 1));
                }
            }
        }

        result.insert(from_direction, dir_result);
    };

    find_paths_from(Direction::Left);
    find_paths_from(Direction::Right);
    find_paths_from(Direction::Up);
    find_paths_from(Direction::Down);

    return result;
}

fn parse_room<'a>(room_str: &'a str) -> Room<'a> {
    let mut parts = room_str.split("\n\n");
    let name_line = parts.next().unwrap();
    let name_offset = name_line.find('"').unwrap() + 1;
    return Room {
        name: name_line.chars().skip(name_offset).next().unwrap(),
        recursive: Grid::from_string(parts.next().unwrap()),
        mundane: Grid::from_string(parts.next().unwrap()),
    };
}

fn path_mundane(room: &Room) -> RoomInfo {
    let mut map: RoomInfo = HashMap::new();
    let top_entry = find_top_entry_point(&room.mundane);
    map.insert(Direction::Up, find_paths_from(top_entry, &room.mundane));
    let bottom_entry = find_bottom_entry_point(&room.mundane);
    map.insert(
        Direction::Down,
        find_paths_from(bottom_entry, &room.mundane),
    );
    let left_entry = find_left_entry_point(&room.mundane);
    map.insert(Direction::Left, find_paths_from(left_entry, &room.mundane));
    let right_entry = find_right_entry_point(&room.mundane);
    map.insert(
        Direction::Right,
        find_paths_from(right_entry, &room.mundane),
    );
    return map;
}

fn find_paths_from(starting_pos: Pos, grid: &Grid) -> HashMap<Direction, usize> {
    let mut seen: HashSet<Pos> = HashSet::new();
    seen.insert(starting_pos);

    let mut result = HashMap::new();

    let mut queue: VecDeque<(Pos, usize)> = VecDeque::new();
    queue.push_back((starting_pos, 0));

    while let Some((p, dist)) = queue.pop_front() {
        for neighbour in grid.neighbours(p.0, p.1) {
            if grid.at(neighbour.0, neighbour.1) == Some('.') {
                if !seen.contains(&neighbour) {
                    if neighbour.0 == 0 {
                        result.insert(Direction::Left, dist + 1);
                    } else if neighbour.0 == grid.width - 1 {
                        result.insert(Direction::Right, dist + 1);
                    } else if neighbour.1 == 0 {
                        result.insert(Direction::Up, dist + 1);
                    } else if neighbour.1 == grid.height - 1 {
                        result.insert(Direction::Down, dist + 1);
                    } else {
                        seen.insert(neighbour);
                        queue.push_back((neighbour, dist + 1));
                    }
                }
            }
        }
    }

    return result;
}

fn find_top_entry_point(room: &Grid) -> Pos {
    for x in 0..room.width {
        if room.at(x, 0) == Some('.') {
            return (x, 0);
        }
    }
    unreachable!();
}

fn find_left_entry_point(room: &Grid) -> Pos {
    for y in 0..room.height {
        if room.at(0, y) == Some('.') {
            return (0, y);
        }
    }
    unreachable!();
}

fn find_bottom_entry_point(room: &Grid) -> Pos {
    for x in 0..room.width {
        if room.at(x, room.height - 1) == Some('.') {
            return (x, room.height - 1);
        }
    }
    unreachable!();
}

fn find_right_entry_point(room: &Grid) -> Pos {
    for y in 0..room.height {
        if room.at(room.width - 1, y) == Some('.') {
            return (room.width - 1, y);
        }
    }
    unreachable!();
}

#[cfg(test)]
mod p1tests {
    use crate::{aoc::AocSolution, day12::Day12};

    #[test]
    fn example1() {
        let inp = "Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"
            .to_string();
        assert_eq!("19472200".to_string(), Day12.calculate(&inp).0);
    }
}
