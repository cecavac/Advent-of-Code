use std::fs::File;
use std::io::{BufRead, BufReader};

use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Node {
    i: usize,
    j: usize,
}

fn distance(node1: &Node, node2: &Node) -> usize {
    let dist_i = (node1.i as isize - node2.i as isize).abs() as usize;
    let dist_j = (node1.j as isize - node2.j as isize).abs() as usize;
    dist_i + dist_j
}

fn read(file_name: &str) -> HashSet<Node> {
    let mut result: HashSet<Node> = HashSet::new();

    let file = File::open(file_name).unwrap();
    let reader = BufReader::new(file);

    for (i, line) in reader.lines().enumerate() {
        for (j, char) in line.unwrap().chars().enumerate() {
            if char == '#' {
                result.insert(
                    Node {
                        i: i,
                        j: j,
                    }
                );
            }
        }
    }
    result
}

fn solve(file_name: &str, include_rotated: bool) -> u32 {
    let input = read(&file_name);
    let mut result = 0;

    for node1 in &input {
        for node2 in &input {
            let node3: Node;
            let node4: Node;

            if (include_rotated && (node1.i > node2.i && node1.j < node2.j))
                || (node1.i == node2.i && node1.j < node2.j) {
                let offset = node1.i - node2.i;
                let d = distance(node1, node2);

                node3 = Node {
                    i: node1.i + d - offset,
                    j: node1.j + offset,
                };
                node4 = Node {
                    i: node2.i + d - offset,
                    j: node2.j + offset,
                };
            } else {
                continue;
            }

            if input.contains(&node3) && input.contains(&node4) {
                result += 1;
            }
        }
    }

    result
}

fn part_1(file_name: &str) -> u32 {
    solve(&file_name, false)
}

fn part_2(file_name: &str) -> u32 {
    solve(&file_name, true)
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
        assert_eq!(part_1("test1.txt"), 5);
        assert_eq!(part_1("input.txt"), 281);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2("test2.txt"), 6);
        assert_eq!(part_2("input.txt"), 944);
    }
}
