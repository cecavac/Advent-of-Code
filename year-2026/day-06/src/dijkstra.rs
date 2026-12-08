use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Node {
    id: u32
}

fn path_encode(from: &Node, to: &Node) -> String {
    format!("{}>{}", from.id, to.id)
}

#[derive(Default)]
struct Dijkstra {
    path_weights: HashMap<String, u32>,
    distances: HashMap<String, u32>,
    transitions: HashMap<Node, Node>,
    nodes: HashSet<Node>,
}

impl Dijkstra {
    fn new() -> Self {
        Self::default()
    }
}

fn build_graph(lighting: &HashMap<u32, HashSet<u32>>, start_node: Node) -> Dijkstra {
    let mut dijkstra = Dijkstra::new();
    dijkstra.nodes.insert(start_node);

    for (id, connections) in lighting {
        let node = Node{id: *id};
        dijkstra.nodes.insert(node);

        for connection in connections {
            let neighbor = Node{id: *connection};

            let key = path_encode(&node, &neighbor);
            dijkstra.path_weights.insert(key.clone(), 1);

            if node == start_node {
                dijkstra.transitions.insert(neighbor, start_node);
                dijkstra.distances.insert(key, 1);
            }
        }
    }

    dijkstra
}

fn process(dijkstra: &mut Dijkstra, start: Node) {
    let mut visited: HashSet<Node> = HashSet::new();
    let mut unvisited: HashSet<Node> = dijkstra.nodes.clone();

    visited.insert(start);
    unvisited.remove(&start);


    loop {
        let mut min: Option<u32> = None;
        let mut min_node: Option<Node> = None;

        for &node in &unvisited {
            let key = path_encode(&start, &node);
            if let Some(distance) = dijkstra.distances.get(&key).copied() {
                if let Some(min_value) = min {
                    if distance < min_value {
                        min = Some(distance);
                        min_node = Some(node);
                    }
                } else {
                    min = Some(distance);
                    min_node = Some(node);
                }
            }
        }

        if let Some(min_value) = min {
            visited.insert(min_node.unwrap());
            unvisited.remove(&min_node.unwrap());

            for &node in &unvisited {
                let proxy_path = path_encode(&min_node.unwrap(), &node);
                if let Some(distance) = dijkstra.path_weights.get(&proxy_path) {
                    let new_distance = min_value + distance;

                    let direct_path = path_encode(&start, &node);
                    match dijkstra.distances.get(&direct_path) {
                        None => {
                            dijkstra.distances.insert(direct_path, new_distance);
                            dijkstra.transitions.insert(node, min_node.unwrap());
                        },
                        Some(direct_distance) => {
                            if new_distance < *direct_distance {
                                dijkstra.distances.insert(direct_path, new_distance);
                                dijkstra.transitions.insert(node, min_node.unwrap());
                            };
                        }
                    };
                }
            }
        } else {
            return;
        }
    }
}


pub fn find_mid(lighting: &HashMap<u32, HashSet<u32>>) -> u32 {
    let mut corners: Vec<u32> = Vec::new();
    for (id, connections) in lighting {
        if connections.len() == 2 {
            corners.push(*id);
        }
    }

    let mut distances: HashMap<u32, Vec<u32>> = HashMap::new();
    for id in lighting.keys() {
        if !corners.contains(id) {
            distances.insert(*id, Vec::new());
        }
    }
    let non_corners: HashSet<u32> = distances.keys().copied().collect();

    for corner in corners {
        let start = Node{id: corner};
        let mut dijkstra = build_graph(&lighting, start);
        process(&mut dijkstra, start);

        for id in &non_corners {
            let target = Node{id: *id};
            let path = path_encode(&start, &target);
            let distance = *dijkstra.distances.get(&path).unwrap();
            distances.get_mut(id).unwrap().push(distance);
        }
    }

    let mut distances_min: HashMap<u32, u32> = HashMap::new();
    for id in &non_corners {
        let mut max: i32 = 0;
        let vector = distances.get(&id).unwrap();

        for i in 0..4 {
            for j in 0..4 {
                if i == j {
                    continue;
                }
                let d = (vector[i] as i32 - vector[j] as i32).abs();
                if d > max {
                    max = d;
                }
            }
        }
        distances_min.insert(*id, max as u32);
    }

    let (&id, _) = distances_min.iter().min_by_key(|&(_, distance)| distance).unwrap();
    id
}

pub fn distance(lighting: &HashMap<u32, HashSet<u32>>, from: u32, to: u32) -> u32 {
    let start_node = Node {
        id: from,
    };
    let end_node = Node {
        id: to,
    };

    let mut dijkstra = build_graph(&lighting, start_node);
    process(&mut dijkstra, start_node);

    let path = path_encode(&start_node, &end_node);
    *dijkstra.distances.get(&path).unwrap()
}

pub fn find_top_left_corner(lighting: &HashMap<u32, HashSet<u32>>, points: [[u32; 3]; 3]) -> (Option<u32>, Vec<(u32, u32)>) {
    let mut corners: Vec<u32> = Vec::new();
    for (id, connections) in lighting {
        if connections.len() == 2 {
            corners.push(*id);
        }
    }

    let mut result: (Option<u32>, Vec<(u32, u32)>) = (None, Vec::new());

    for corner in corners {
        let start = Node{id: corner};
        let mut dijkstra = build_graph(&lighting, start);
        process(&mut dijkstra, start);

        let mut distances: [u32; 3] = [0; 3];
        let mut min_x = points[0][1];
        let mut min_y = points[0][2];

        for i in 0..distances.len() {
            let point = points[i];
            let path = path_encode(&start, &Node{id: point[0]});
            distances[i] = *dijkstra.distances.get(&path).unwrap();

            min_x = min_x.min(point[1]);
            min_y = min_x.min(point[2]);
        }

        // Find corner coordinate candidates matching distance and range constraints
        for x in 1..=min_x {
            // point_x - x + point_y - y = distance
            // y = point_x - x + point_y - distance

            let mut y_candidates: [i32; 3] = [0; 3];
            for i in 0..distances.len() {
                let point = points[i];
                y_candidates[i] = point[1] as i32 - x as i32 + point[2] as i32 - distances[i] as i32;
            }

            if y_candidates[0] <= 0
                || y_candidates[0] > min_y as i32
                || y_candidates[0] != y_candidates[1]
                || y_candidates[1] != y_candidates[2] {
                    continue;
            }

            result.0 = Some(corner);
            result.1.push((x as u32, y_candidates[0] as u32));
        }
    }

    result
}
