use std::fs::File;
use std::io::{BufRead, BufReader};


struct Spec {
    seed: String,
    start: usize,
    len: usize,
}

fn read(file_name: &str) -> Spec {
    let file = File::open(file_name).unwrap();
    let reader = BufReader::new(file);
    let mut lines = reader.lines().into_iter();

    let seed_data = lines.next().unwrap().unwrap();
    let seed = seed_data.split(" ").nth(1).unwrap();
    let start = lines.next().unwrap().unwrap()
        .split(" ").nth(2).unwrap()
        .parse::<usize>().unwrap() - 1;
    let len = lines.next().unwrap().unwrap()
        .split(" ").nth(2).unwrap()
        .parse::<usize>().unwrap();

    Spec {
        seed: seed.into(),
        start: start,
        len: len,
    }
}

fn find_previous_position(seed: &Vec<char>, i: usize) -> usize {
    if i < seed.len() {
        return  i;
    }

    // Each batch extension can be modelled as arithmetic series
    // Sum = n * (2 * a1 + (n - 1) * d) / 2
    // Sum = n * (2 * 1 + (n - 1) * 1) / 2
    // Sum = n * (1 + n) / 2
    // 0 = n2 + n - 2 * Sum

    // Solve for n
    // n = (-b +/- sqrt(b * b - 4 * a * c)) / (2 * a)
    // n = (-1 +/- sqrt(1 + 4 * 1 * 2 * Sum)) / (2 * 1)
    // n = (-1 + sqrt(1 + 8 * Sum)) / 2
    let j = (i - seed.len() + 1) as f64;
    let n: f64 = (-1.0 + (1.0 + 8.0 * j).sqrt()) / 2.0;

    let mut order = n as usize;
    if (order as f64) < n {
        order += 1;
    }

    // Sum = n * (1 + n) / 2
    let sentinel = order * (1 + order) / 2;
    // Position from the end sentinel in the current order batch
    let distance = sentinel - j as usize;

    order + distance - 1
}

fn solve(file_name: &str, add: usize) -> String {
    let input = read(&file_name);
    let seed: Vec<char> = input.seed.chars().collect();
    let mut output: Vec<char> = Vec::new();

    let start = input.start + add;
    let end = start + input.len;
    for i in start..end {
        let mut j = i;
        while j >= seed.len() {
            j = find_previous_position(&seed, j);
        }
        output.push(seed[j]);
    }

    output.iter().collect()
}

fn part_1(file_name: &str) -> String {
    solve(&file_name, 0)
}

fn part_2(file_name: &str) -> String {
    solve(&file_name, 100000000000000)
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
        assert_eq!(part_1("test1.txt"), "dceacbed");
        assert_eq!(part_1("input.txt"), "krbknbpwkngqpwkr");
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2("test1.txt"), "edebcaac");
        assert_eq!(part_2("input.txt"), "bgqkwkrbgqpwnkrb");
    }
}
