use std::collections::HashMap;
use std::fs;

const SEQUENCE: [char; 6]  = ['r', 'o', 'y', 'g', 'b', 'v'];

fn read_input(file_name: &str) -> Vec<char> {
    let input = fs::read_to_string(file_name).unwrap();
    input.chars().collect()
}

fn get_distance(current: char, next: char) -> isize {
    let i = SEQUENCE.iter().position(|&c| c == current).unwrap();
    let j = SEQUENCE.iter().position(|&c| c == next).unwrap();

    let mut distance = j as isize - i as isize;
    if distance <= 0 {
        distance += SEQUENCE.len() as isize;
    }
    distance
}

fn solve1(input: &Vec<char>) -> isize {
    let mut current = SEQUENCE[0];
    let mut result = 0;

    for &color in input {
        result += get_distance(current, color);
        current = color;
    }

    result
}

fn solve2(input: &Vec<char>) -> isize {
    let mut distances: HashMap<char, isize> = HashMap::new();
    for c in SEQUENCE {
        distances.insert(c, get_distance(SEQUENCE[0], c));
    }

    let mut sorted_input = input.clone();
    sorted_input.sort_by_key(|&k| distances.get(&k).unwrap());
    sorted_input.reverse();

    solve1(&sorted_input)
}

fn part_1(input: &Vec<char>) -> isize {
    solve1(&input)
}

fn part_2(input: &Vec<char>) -> isize {
    solve2(&input)
}

fn main() {
    let input  = read_input("input.txt");
    println!("Result1: {}", part_1(&input));
    println!("Result2: {}", part_2(&input));
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let input  = read_input("test1.txt");
        assert_eq!(part_1(&input), 16);

        let input  = read_input("input.txt");
        assert_eq!(part_1(&input), 3798);
    }

    #[test]
    fn test_part_2() {
        let input  = read_input("test2.txt");
        assert_eq!(part_2(&input), 103);

        let input  = read_input("input.txt");
        assert_eq!(part_2(&input), 6313);
    }
}
