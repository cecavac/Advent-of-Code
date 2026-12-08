use std::fs::File;
use std::io::{BufRead, BufReader};

use std::collections::HashMap;

#[derive(Default)]
struct Map {
    positions: HashMap<String, (i32, i32)>,
    from: Vec<(String, i32, i32, String)>,
    between: Vec<(String, String, String)>,
}

impl Map {
    fn new() -> Self {
        Self::default()
    }
}

fn read(file_name: &str) -> Map {
    let mut map = Map::new();

    let file = File::open(file_name).unwrap();
    let reader = BufReader::new(file);

    for line in reader.lines() {
        let line = line.unwrap();

        let adjusted_line = line
            .replace("+", "")
            .replace(",", " ")
            .replace("-0", "0");
        let mut elements = adjusted_line.split(" ");

        let id = elements.next().unwrap();
        elements.next();
        if line.contains("at") {
            elements.next();
            let i = elements.next().unwrap().parse::<i32>().unwrap();
            let j = elements.next().unwrap().parse::<i32>().unwrap();
            map.positions.insert(id.into(), (i, j));
        } else if line.contains("from") {
            let i = elements.next().unwrap().parse::<i32>().unwrap();
            let j = elements.next().unwrap().parse::<i32>().unwrap();
            elements.next();
            let from = elements.next().unwrap();
            map.from.push((id.into(), i, j, from.into()));
            map.from.push((from.into(), -i, -j, id.into()));
        } else {
            elements.next();
            let first = elements.next().unwrap();
            elements.next();
            let second = elements.next().unwrap();
            map.between.push((id.into(), first.into(), second.into()));
            map.between.push((id.into(), second.into(), first.into()));
        }
    }

    for between1 in &map.between {
        for between2 in &map.between {
            let mut from0: Vec<(String, i32, i32, String)> = Vec::new();
            let mut from1: Vec<(String, i32, i32, String)> = Vec::new();
            let mut from2: Vec<(String, i32, i32, String)> = Vec::new();

            for from in &map.from {
                if from.0 == between1.0 && from.3 == between2.0 {
                    from0.push(from.clone());
                }
                if from.0 == between1.1 && from.3 == between2.1 {
                    from1.push(from.clone());
                }
                if from.0 == between1.2 && from.3 == between2.2 {
                    from2.push(from.clone());
                }
            }

            // A-B-C && D-E-F && A -> D && C -> F => B -> E
            if from1.len() != 0 && from2.len() != 0 && from0.len() == 0 {
                let i = (from1[0].1 + from2[0].1) / 2;
                let j = (from1[0].2 + from2[0].2) / 2;
                map.from.push((between1.0.clone(), i, j, between2.0.clone()));
            }
        }
    }

    loop {
        let count = map.positions.len();

        for from in &map.from {
            if !map.positions.contains_key(&from.0)
                && map.positions.contains_key(&from.3){
                let mut position = map.positions.get(&from.3).unwrap().clone();
                position.0 += from.1;
                position.1 += from.2;
                map.positions.insert(from.0.clone(), position);
            }
        }

        for between in &map.between {
            if !map.positions.contains_key(&between.0)
                && map.positions.contains_key(&between.1)
                && map.positions.contains_key(&between.2) {
                let i = (map.positions.get(&between.1).unwrap().0 + map.positions.get(&between.2).unwrap().0) / 2;
                let j = (map.positions.get(&between.1).unwrap().1 + map.positions.get(&between.2).unwrap().1) / 2;
                map.positions.insert(between.0.clone(), (i, j));
            }

            if map.positions.contains_key(&between.0)
                && !map.positions.contains_key(&between.1)
                && map.positions.contains_key(&between.2) {
                let i = map.positions.get(&between.0).unwrap().0 * 2 - map.positions.get(&between.2).unwrap().0;
                let j = map.positions.get(&between.0).unwrap().1 * 2 - map.positions.get(&between.2).unwrap().1;
                map.positions.insert(between.1.clone(), (i, j));
            }

            if map.positions.contains_key(&between.0)
                && map.positions.contains_key(&between.1)
                && !map.positions.contains_key(&between.2) {
                let i = map.positions.get(&between.0).unwrap().0 * 2 - map.positions.get(&between.1).unwrap().0;
                let j = map.positions.get(&between.0).unwrap().1 * 2 - map.positions.get(&between.1).unwrap().1;
                map.positions.insert(between.2.clone(), (i, j));
            }
        }

        for between1 in &map.between {
            for between2 in &map.between {
                // A-B-C & A-D-C => B == C
                if between1.0 != between2.0
                    && between1.1 == between2.1
                    && between1.2 == between2.2
                    && map.positions.contains_key(&between1.0)
                    && !map.positions.contains_key(&between2.0) {
                        map.positions.insert(between2.0.clone(), map.positions.get(&between1.0).unwrap().clone());
                }

                // A-B-C & A-B-D => C == D
                if between1.0 == between2.0
                    && between1.1 == between2.1
                    && between1.2 != between2.2
                    && map.positions.contains_key(&between1.2)
                    && !map.positions.contains_key(&between2.2) {
                        map.positions.insert(between2.0.clone(), map.positions.get(&between1.2).unwrap().clone());
                }
            }
        }

        if map.positions.contains_key("SHOVEL") && map.positions.contains_key("X") {
            break;
        }

        if count == map.positions.len() {
            println!("{}", count);
            break;
        }
    }

    map
}

fn solve(map: &Map, target: String) -> String {
    let (i,j) = map.positions.get(&target).unwrap();
    format!("{},{}", i, j)
}

fn part_1(map: &Map) -> String {
    solve(&map, "SHOVEL".into())
}

fn part_2(map: &Map) -> String {
    solve(&map, "X".into())
}

fn main() {
    let map = read("input.txt");
    println!("Result1: {}", part_1(&map));
    println!("Result2: {}", part_2(&map));
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let map = read("test1.txt");
        assert_eq!(part_1(&map), "10185,13797");

        let map = read("input.txt");
        assert_eq!(part_1(&map), "17123,16607");
    }

    #[test]
    fn test_part_2() {
        let map = read("input.txt");
        assert_eq!(part_2(&map), "15118,10591");
    }
}
