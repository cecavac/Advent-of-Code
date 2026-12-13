use std::collections::{HashSet, HashMap};
use std::fs;

type Grid = Vec<Vec<char>>;
type RecursiveGrid = Vec<Vec<CompressedRoom>>;
type Path = (Point, Point);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Point {
    i: usize,
    j: usize,
}

#[derive(Debug)]
struct Room {
    recursive: Grid,
    mundane: Grid,
}

#[derive(Debug, Clone)]
struct CompressedRoom {
    recursive: Grid,
    links: HashMap<Path, u64>,
    edges: Edges,
}

#[derive(Debug, Clone, Default)]
struct Edges {
    left: HashSet<Point>,
    right: HashSet<Point>,
    top: HashSet<Point>,
    bottom: HashSet<Point>,
    all: HashSet<Point>,
}

const OFFSETS: [(isize, isize); 4] = [(0, 1), (0, -1), (1, 0), (-1, 0)];

impl Edges {
    fn new() -> Edges {
        Edges::default()
    }

    fn add_left(&mut self, point: Point) {
        self.left.insert(point);
        self.all.insert(point);
    }

    fn add_right(&mut self, point: Point) {
        self.right.insert(point);
        self.all.insert(point);
    }

    fn add_top(&mut self, point: Point) {
        self.top.insert(point);
        self.all.insert(point);
    }

    fn add_bottom(&mut self, point: Point) {
        self.bottom.insert(point);
        self.all.insert(point);
    }
}


fn read(file_name: &str) -> HashMap<char, Room> {
    let mut rooms: HashMap<char, Room> = HashMap::new();

    let input = fs::read_to_string(file_name).unwrap();
    for room_data in input.split("\n\n\n") {
        let mut sections =  room_data.split("\n\n");

        let name_data = sections.next().unwrap();
        let name = name_data
            .replace("Room \"", "")
            .replace("\":", "");
        assert!(name.len() == 1);
        let name = name.chars().next().unwrap();

        let recursive_data = sections.next().unwrap().split("\n");
        let recursive: Grid = recursive_data
            .map(|x| x.chars().collect())
            .collect();

        let mundane_data = sections.next().unwrap().split("\n");
        let mundane: Grid = mundane_data
            .map(|x| x.chars().collect())
            .collect();

        rooms.insert(name, Room { recursive, mundane });
    }

    rooms
}

fn mundane_expansion(recursive: &Grid, rooms: &HashMap<char, Room>) -> Grid {
    let size = recursive.len();
    let expanded_size = size * size;
    let mut result: Grid = vec![vec![' '; expanded_size]; expanded_size];

    for i in 0..size {
        for j in 0..size {
            let inner_grid = &rooms.get(&recursive[i][j]).unwrap().mundane;
            for inner_grid_i in 0..size {
                for inner_grid_j in 0..size {
                    let expanded_i = i * size + inner_grid_i;
                    let expanded_j = j * size + inner_grid_j;
                    result[expanded_i][expanded_j] = inner_grid[inner_grid_i][inner_grid_j];
                }
            }
        }
    }

    result
}

fn get_grid_links(grid: &Grid) -> HashMap<Path, u64> {
    let size = grid.len();
    let mut links: HashMap<Path, u64> = HashMap::new();

    for i in 0..size {
        for j in 0..size {
            if grid[i][j] != '.' {
                continue;
            }

            let point1 = Point { i, j };
            if 0 < i && grid[i - 1][j] == '.' {
                let point2 = Point { i: i - 1, j };
                links.insert((point1, point2), 1);
                links.insert((point2, point1), 1);
            }
            if 0 < j && grid[i][j - 1] == '.' {
                let point2 = Point { i, j: j - 1 };
                links.insert((point1, point2), 1);
                links.insert((point2, point1), 1);
            }
        }
    }

    links
}

fn compress_mundane_room(expanded: &Grid, recursive: &Grid) -> CompressedRoom {
    let mut edges = Edges::new();
    let size = expanded.len();
    let last = size - 1;
    for i in 0..size {
        if expanded[i][0] == '.' {
            edges.add_left(Point { i, j: 0 });
        }
        if expanded[i][last] == '.' {
            edges.add_right(Point { i, j: last });
        }
    }
    for j in 0..size {
        if expanded[0][j] == '.' {
            edges.add_top(Point { i: 0, j });
        }
        if expanded[last][j] == '.' {
            edges.add_bottom(Point { i: last, j });
        }
    }

    let grid_links = get_grid_links(expanded);
    let links = edge_pairs_distances(&grid_links, &edges.all);
    CompressedRoom { recursive: recursive.clone(), links, edges }
}

fn adjust_points(room: &mut CompressedRoom, i: usize, j: usize, room_size: usize) {
    let adjust = |mut point: Point| {
        point.i += i * room_size;
        point.j += j * room_size;
        point
    };

    room.edges.all = room.edges.all.drain().map(adjust).collect();
    room.edges.left = room.edges.left.drain().map(adjust).collect();
    room.edges.right = room.edges.right.drain().map(adjust).collect();
    room.edges.top = room.edges.top.drain().map(adjust).collect();
    room.edges.bottom = room.edges.bottom.drain().map(adjust).collect();

    let old_links = room.links.clone();
    room.links = HashMap::new();
    for ((from, to), distance) in old_links {
        let adjusted_path = (adjust(from), adjust(to));
        room.links.insert(adjusted_path, distance);
    }
}

fn recursive_expansion(
    recursive: &Grid,
    rooms: &HashMap<char, CompressedRoom>,
    room_size: usize,
) -> RecursiveGrid {
    let size = recursive.len();
    let mut result: RecursiveGrid = Vec::new();

    for i in 0..size {
        let mut row: Vec<CompressedRoom> = Vec::new();
        for j in 0..size {
            let mut room: CompressedRoom = rooms.get(&recursive[i][j]).unwrap().clone();
            adjust_points(&mut room, i, j, room_size);
            row.push(room);
        }
        result.push(row);
    }

    result
}

fn edge_pairs_distances(
    links: &HashMap<Path, u64>,
    all_points: &HashSet<Point>,
) -> HashMap<Path, u64> {
    let mut linked: HashMap<Point, Vec<(Point, u64)>> = HashMap::new();
    for (&(point1, point2), &distance) in links {
        linked.entry(point1).or_default().push((point2, distance));
    }

    let mut new_links: HashMap<Path, u64> = HashMap::new();
    for &start in all_points {
        let mut best_distances: HashMap<Point, u64> = HashMap::new();
        let mut stack: Vec<(Point, u64)> = Vec::new();
        best_distances.insert(start, 0);
        stack.push((start, 0));

        while let Some((point, distance)) = stack.pop() {
            if distance > best_distances[&point] {
                continue;
            }

            if let Some(neighbors) = linked.get(&point) {
                for &(neighbor, neighbor_distance) in neighbors {
                    let new_distance = distance + neighbor_distance;
                    if new_distance < *best_distances.get(&neighbor).unwrap_or(&u64::MAX) {
                        best_distances.insert(neighbor, new_distance);
                        stack.push((neighbor, new_distance));
                    }
                }
            }
        }

        for &target in all_points {
            if target != start {
                if let Some(&d) = best_distances.get(&target) {
                    new_links.insert((start, target), d);
                }
            }
        }
    }
    new_links
}

fn prune_unreachable(room: &mut CompressedRoom) {
    let reachable: HashSet<Point> = room.links.keys()
        .map(|(from, _)| *from)
        .collect();

    room.edges.all.retain(|point| reachable.contains(point));
    room.edges.left.retain(|point| reachable.contains(point));
    room.edges.right.retain(|point| reachable.contains(point));
    room.edges.top.retain(|point| reachable.contains(point));
    room.edges.bottom.retain(|point| reachable.contains(point));
}

fn compress_recursive_room(input: &Vec<Vec<CompressedRoom>>, recursive: &Grid) -> CompressedRoom {
    let size = input.len();
    let all_points: HashSet<Point> = input.iter().flatten()
        .flat_map(|room| room.edges.all.clone())
        .collect();
    let mut all_links: HashMap<Path, u64> = input.iter().flatten()
        .flat_map(|room| room.links.clone())
        .collect();

    // Link adjacent rooms/doors
    for point1 in &all_points {
        for (offset_i, offset_j) in OFFSETS {
            let new_i = point1.i as isize + offset_i;
            let new_j = point1.j as isize + offset_j;

            let point2 = Point { i: new_i as  usize, j: new_j as usize };
            if all_points.contains(&point2) {
                all_links.insert((*point1, point2), 1);
            }
        }
    }

    // Edges are now the exposed edges of the most outer rooms
    let mut edges = Edges::new();
    let last = size - 1;
    for i in 0..size {
        edges.left.extend(input[i][0].edges.left.iter().copied());
        edges.all.extend(input[i][0].edges.left.iter().copied());

        edges.right.extend(input[i][last].edges.right.iter().copied());
        edges.all.extend(input[i][last].edges.right.iter().copied());
    }
    for j in 0..size {
        edges.top.extend(input[0][j].edges.top.iter().copied());
        edges.all.extend(input[0][j].edges.top.iter().copied());

        edges.bottom.extend(input[last][j].edges.bottom.iter().copied());
        edges.all.extend(input[last][j].edges.bottom.iter().copied());
    }

    let links = edge_pairs_distances(&all_links, &edges.all);
    let mut room = CompressedRoom { recursive: recursive.clone(), links, edges };
    prune_unreachable(&mut room);
    room
}

fn solve(file_name: &str) -> u64 {
    let rooms = read(file_name);

    let mut compressed_rooms: HashMap<char, CompressedRoom> = HashMap::new();
    for (name, room) in &rooms {
        let emr = mundane_expansion(&room.recursive, &rooms);
        let cmr = compress_mundane_room(&emr, &room.recursive);
        compressed_rooms.insert(*name, cmr);
    }

    let scale = rooms[&'T'].mundane.len();
    let mut room_size = scale * scale;
    for _ in 0..8 {
        let mut new_compressed_rooms: HashMap<char, CompressedRoom> = HashMap::new();
        for (name, room) in &compressed_rooms {
            let err = recursive_expansion(&room.recursive, &compressed_rooms, room_size);
            let cmr = compress_recursive_room(&err, &room.recursive);
            new_compressed_rooms.insert(*name, cmr);
        }
        compressed_rooms = new_compressed_rooms;
        room_size *= scale;
    }

    let target = compressed_rooms.get(&'T').unwrap();
    let mut result: u64 = u64::MAX;
    for left in &target.edges.left {
        for right in &target.edges.right {
            let path = (*left, *right);
            if let Some(distance) = target.links.get(&path) {
                result = result.min(*distance);
            }
        }
    }

    result
}

fn main() {
    println!("Result: {}", solve("input.txt"));
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        assert_eq!(solve("test1.txt"), 19472200);
        assert_eq!(solve("input.txt"), 960368508048404);
    }
}
