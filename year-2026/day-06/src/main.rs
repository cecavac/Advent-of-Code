use std::fs::File;
use std::io::{BufRead, BufReader};
use std::collections::{HashSet, HashMap};

mod dijkstra;

const KNOWN_POINTS: [[u32; 3]; 3] = [
    [1, 47, 30],
    [2, 29, 59],
    [3, 56, 35]
];

fn read(file_name: &str) -> HashMap<u32, HashSet<u32>> {
    let mut result: HashMap<u32, HashSet<u32>> = HashMap::new();

    let file = File::open(file_name).unwrap();
    let reader = BufReader::new(file);

    for line in reader.lines() {
        let line = line.unwrap().replace("-", ",");
        let mut elements = line.split(",");

        let id = elements.next().unwrap()
            .parse::<u32>().unwrap();

        let mut connected: HashSet<u32> = HashSet::new();
        while let Some(connected_id) = elements.next() {
            connected.insert(connected_id.parse::<u32>().unwrap());
        }

        result.insert(id, connected);
    }

    fill_missing_info(&result)
}

fn fill_missing_info(lighting: &HashMap<u32, HashSet<u32>>) -> HashMap<u32, HashSet<u32>> {
    let mut complete_lighting: HashMap<u32, HashSet<u32>> = HashMap::new();

    for (id, connections) in lighting {
        for connection in connections.iter() {
            complete_lighting.entry(*id).or_default().insert(*connection);
            complete_lighting.entry(*connection).or_default().insert(*id);
        }
    }

    complete_lighting
}

fn part_1(file_name: &str) -> u32 {
    let lighting = read(&file_name);
    dijkstra::find_mid(&lighting)
}

fn part_2(file_name: &str) -> String {
    let lighting = read(&file_name);

    let mut distances: [u32; KNOWN_POINTS.len()] = [0; KNOWN_POINTS.len()];
    for i in 0..KNOWN_POINTS.len() {
        let point = KNOWN_POINTS[i];
        distances[i] = dijkstra::distance(&lighting, point[0], 2026);
    }

    let corner = dijkstra::find_top_left_corner(&lighting, KNOWN_POINTS);
    let corner_distance: u32= dijkstra::distance(&lighting, corner.0.unwrap(), 2026);

    for x in 0i32..100 {
        for y in 0i32..100 {
            let mut matching = true;
            for i in 0..KNOWN_POINTS.len() {
                let point = KNOWN_POINTS[i];
                let distance = (point[1] as i32 - x).abs() + (point[2] as i32 - y).abs();
                if distance as u32 != distances[i] {
                    matching = false;
                    break;
                }
            }

            if !matching {
                continue;
            }

            for corner_candidate in &corner.1 {
                let x_distance = (corner_candidate.0 as i32 - x).abs() as u32;
                let y_distance = (corner_candidate.1 as i32 - y).abs() as u32;
                let corner_distance_match = x_distance + y_distance;
                if corner_distance == corner_distance_match {
                    return format!("{},{}", x, y);
                }
            }
        }
    }

    panic!("2026 not found!")
}

fn main() {
    let file_name = "input.txt";
    println!("Result1: {}", part_1(&file_name));
    println!("Result2: {}", part_2(&file_name));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        assert_eq!(part_1("test1.txt"), 6);
        assert_eq!(part_1("input.txt"), 1142);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2("input.txt"), "35,57");
    }
}
