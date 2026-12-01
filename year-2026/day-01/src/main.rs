use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn read(file_name: &str) -> Vec<i32> {
    let mut result: Vec<i32> = Vec::new();

    let file = File::open(file_name).unwrap();
    let reader = BufReader::new(file);

    for line in reader.lines() {
        let value = line.unwrap().parse::<i32>().unwrap();
        result.push(value);
    }
    result
}

fn solve(file_name: &str, ascending: bool) -> i32 {
    let mut map: HashMap<i32, i32> = HashMap::new();

    for id in read(&file_name) {
        map.entry(id).and_modify(|counter| *counter += 1).or_insert(1);
    }

    let mut vectored_map: Vec<(i32, i32)> = map.into_iter().collect();
    if ascending {
        vectored_map.sort_by_key(|&(_, value)| value);
    } else {
        vectored_map.sort_by_key(|&(_, value)| std::cmp::Reverse(value));
    }

    vectored_map.iter().take(3).map(|&(id, _)| id).product()
}

fn part_1(file_name: &str) -> i32 {
    solve(&file_name, false)
}

fn part_2(file_name: &str) -> i32 {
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
        assert_eq!(part_1("test1.txt"), 186276);
        assert_eq!(part_1("input.txt"), 236505828);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2("test1.txt"), 193050);
        assert_eq!(part_2("input.txt"), 275757876);
    }
}
