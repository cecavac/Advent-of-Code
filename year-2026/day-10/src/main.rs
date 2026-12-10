use std::fs;
use std::collections::HashMap;


#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Point {
    pub i: usize,
    pub j: usize,
}

pub struct Area {
    map: Vec<Vec<char>>,
    heatmap: Vec<Vec<usize>>,
    robots: Vec<Point>,
}

fn build_heatmap(map: &[Vec<char>], shelters: &[Point]) -> Vec<Vec<usize>> {
    let height = map.len();
    let width = map[0].len();
    let mut heatmap: Vec<Vec<usize>> = vec![vec![0; width]; height];

    for shelter in shelters {
        heatmap[shelter.i][shelter.j] = 1;
    }

    let mut changed = true;
    while changed {
        changed = false;

        for i in 0..height {
            for j in 0..width {
                if map[i][j] != '#' {
                    let neighbors: [usize; 4] = [
                        heatmap[i - 1][j],
                        heatmap[i + 1][j],
                        heatmap[i][j - 1],
                        heatmap[i][j + 1],
                    ];

                    let valid_neighbors: Vec<_> = neighbors.into_iter().filter(|&x| x > 0).collect();
                    if valid_neighbors.len() > 0 && heatmap[i][j] == 0 {
                        heatmap[i][j] = valid_neighbors.iter().min().unwrap() + 1;
                        changed = true;
                    }
                }
            }
        }
    }

    heatmap
}

pub fn read(file_name: &str) -> Vec<Area> {
    let mut areas: Vec<Area> = Vec::new();
    let input = fs::read_to_string(file_name).unwrap();
    let mut sections = input.split("\n\n");

    while let Some(section) = sections.next() {
        let mut map: Vec<Vec<char>> = Vec::new();
        let mut robots: Vec<Point> = Vec::new();
        let mut shelters: Vec<Point> = Vec::new();

        let mut lines = section.split("\n");
        while let Some(line) = lines.next() {
            map.push(line.chars().collect());
        }

        let height = map.len();
        let width = map[0].len();
        for i in 0..height {
            for j in 0..width {
                if map[i][j] == '@' {
                    robots.push(Point{ i, j });
                }
                if map[i][j] == 'S' {
                    shelters.push(Point{ i, j });
                }
            }
        }

        let heatmap = build_heatmap(&map, &shelters);
        areas.push(Area { map, heatmap, robots });
    }

    areas
}

fn find_shortest_grouped(
    area: &Area,
    from: &[Point],
    cache: &mut HashMap<Vec<Point>, u64>,
    distance: u64,
    best: &mut u64,
) -> Option<u64> {
    if distance >= *best {
        return None;
    }

    if let Some(cached) = cache.get(from) {
        if *cached <= distance {
            return None;
        }
    }
    cache.insert(from.to_vec(), distance);

    let mut selection: Vec<(usize, Vec<Point>)> = Vec::new();
    for direction in ['D', 'R', 'L', 'U'] {
        let mut changed = false;
        let mut new_points: Vec<Point> = Vec::new();
        for point in from {
            let mut new_point = point.clone();
            match direction {
                'D' => new_point.i += 1,
                'U' => new_point.i -= 1,
                'L' => new_point.j -= 1,
                'R' => new_point.j += 1,
                _ => unreachable!()
            }

            if area.map[new_point.i][new_point.j] == '#' {
                // Don't move
                new_points.push(point.clone());
            } else {
                new_points.push(new_point);
                changed = true;
            }
        }

        if !changed {
            continue;
        }

        let mut heat_score = 0;
        for new_point in &new_points {
            heat_score += area.heatmap[new_point.i][new_point.j];
        }

        selection.push((heat_score, new_points));
    }
    selection.sort_by_key(|&(heat_score, _)| heat_score);

    let mut results: Vec<u64> = Vec::new();
    'outer: for (_, new_points) in selection {
        if distance >= *best {
            break;
        }

        let mut all_in_shelters = true;
        for point in &new_points {
            if distance + area.heatmap[point.i][point.j] as u64 - 1 >= *best {
                continue 'outer;
            }

            if area.map[point.i][point.j] != 'S' {
                all_in_shelters = false;
            }
        }
        if all_in_shelters {
            *best = (*best).min(distance);
            return Some(distance);
        }

        if let Some(result) = find_shortest_grouped(
            area,
            &new_points,
            cache,
            distance + 1,
            best,
        ) {
            results.push(result);
        }
    }

    return results.iter().copied().min()
}


fn solve(file_name: &str, grouped: bool) -> u64 {
    let areas = read(file_name);
    let mut result = 1;

    for area in areas {
        let mut distance = 0;
        let mut robot_groups: Vec<Vec<Point>> = Vec::new();
        if grouped {
            robot_groups.push(area.robots.clone());
        } else {
            for robot in &area.robots {
                robot_groups.push(vec![*robot]);
            }
        }

        for robot_group in robot_groups {
            let mut best: u64 = 600;
            let mut cache: HashMap<Vec<Point>, u64> = HashMap::new();

            distance += find_shortest_grouped(
                &area,
                &robot_group,
                &mut cache,
                1,
                &mut best,
            ).unwrap();
        }

        result *= distance;
    }

    result
}

fn part_1(file_name: &str) -> u64 {
    solve(file_name, false)
}

fn part_2(file_name: &str) -> u64 {
    solve(file_name, true)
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
        assert_eq!(part_1("test1.txt"), 48384);
        assert_eq!(part_1("input.txt"), 47145369600);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2("test1.txt"), 11424);
        assert_eq!(part_2("input.txt"), 1107025500);
    }
}
