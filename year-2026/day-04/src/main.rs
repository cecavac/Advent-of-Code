use std::fs::File;
use std::io::{BufRead, BufReader};

use std::collections::HashSet;


fn best_pattern(label: &Vec<char>) -> usize {
    for i in 1..label.len() {
        let mut valid = true;

        for j in 0..i {
            let mut elements_at_position: HashSet<char> = HashSet::new();

            for z in 0..label.len() {
                let index = j + i * z;
                if index < label.len() {
                    elements_at_position.insert(label[index]);
                } else {
                    break;
                }
            }

            if !((elements_at_position.len() == 1)
                || (elements_at_position.len() == 2 && elements_at_position.contains(&'?'))) {
                valid = false;
                break;
            }
        }

        if valid {
            return i;
        }
    }


    label.len()
}

fn read(file_name: &str) -> Vec<Vec<char>> {
    let mut result: Vec<Vec<char>> = Vec::new();

    let file = File::open(file_name).unwrap();
    let reader = BufReader::new(file);

    for line in reader.lines() {
        result.push(line.unwrap().chars().collect());
    }
    result
}

fn part_1(file_name: &str) -> usize {
    let mut result = 0;

    let labels = read(&file_name);
    for label in labels {
        let r= best_pattern(&label);
        result += r;
    }

    result
}

fn part_2(file_name: &str) -> usize {
    let labels = read(&file_name);
    let mut big_label: Vec<char> = Vec::new();

    for label in labels {
        big_label.extend(label);
    }

    best_pattern(&big_label)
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
        assert_eq!(part_1("test1.txt"), 16);
        assert_eq!(part_1("input.txt"), 8048);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2("test2.txt"), 16);
        assert_eq!(part_2("input.txt"), 1846);
    }
}
