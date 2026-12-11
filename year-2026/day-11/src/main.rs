use std::fs::File;
use std::io::{BufRead, BufReader};

enum Condition {
    GT(i64),
    LT(i64),
}

enum Instruction {
    ADD(i64),
    SUB(i64),
}

fn read(file_name: &str) -> Vec<(Instruction, Option<Condition>)> {
    let mut instructions: Vec<(Instruction, Option<Condition>)> = Vec::new();

    let file = File::open(file_name).unwrap();
    let reader = BufReader::new(file);

    for line in reader.lines() {
        let line = line.unwrap();
        let mut elements = line.split(" ");
        let add = line.contains("+");
        let gt = line.contains(">");
        let lt = line.contains("<");

        let op1 = elements.nth(2).unwrap();
        let op2 = elements.nth(1).unwrap();

        let mut condition: Option<Condition> = None;
        if gt || lt {
            let cond_value = elements.nth(3).unwrap().parse::<i64>().unwrap();
            if gt {
                condition = Some(Condition::GT(cond_value));
            } else {
                condition = Some(Condition::LT(cond_value));
            }
        }

        let instruction = if add {
            let value = op2.parse::<i64>().unwrap();
            Instruction::ADD(value)
        } else {
            let value = op1.parse::<i64>().unwrap();
            Instruction::SUB(value)
        };
        instructions.push((instruction, condition));
    }

    instructions
}

fn run(instructions: &[(Instruction, Option<Condition>)], start: i64) -> i64 {
    let mut acc = start;

    for instruction in instructions {
        let new_acc = match instruction.0 {
            Instruction::ADD(value) => acc + value,
            Instruction::SUB(value) => value - acc,
        };

        match instruction.1 {
            Some(Condition::GT(value)) => {
                if acc > value {
                    acc = new_acc;
                }
            },
            Some(Condition::LT(value)) => {
                if acc < value {
                    acc = new_acc;
                }
            },
            None => acc = new_acc,
        };
    }

    acc
}

fn reverse_run(instructions: &[(Instruction, Option<Condition>)], end: i64) -> i64 {
    let mut ranges: Vec<(i64, i64)> = vec![(end, end)];

    for instruction in instructions.iter().rev() {
        let mut previous_ranges: Vec<((i64, i64),(i64, i64))> = Vec::new();
        for (range_start, range_end) in ranges {
            let new_acc = match instruction.0 {
                Instruction::ADD(value) => {
                    (range_start - value, range_end - value)
                },
                Instruction::SUB(value) => {
                    (value - range_end, value - range_start)
                },
            };
            previous_ranges.push((new_acc, (range_start, range_end)));
        }

        let mut conditional_previous_ranges: Vec<(i64, i64)> = Vec::new();
        match instruction.1 {
            Some(Condition::GT(value)) => {
                for (new_range, old_range) in previous_ranges {
                    if new_range.1 > value  {
                        let mut low = (value + 1).max(new_range.0);
                        let high = new_range.1;
                        if high < low {
                            low = high;
                        }

                        conditional_previous_ranges.push((low, high));
                    }

                    if old_range.0 <= value {
                        let low = old_range.0;
                        let high = value.min(old_range.1);

                        conditional_previous_ranges.push((low, high));
                    }
                }
            },
            Some(Condition::LT(value)) => {
                for (new_range, old_range) in previous_ranges {
                    if new_range.0 < value  {
                        let low = new_range.0;
                        let mut high = (value - 1).min(new_range.1);
                        if high < low {
                            high = low;
                        }

                        conditional_previous_ranges.push((low, high));
                    }

                    if old_range.1 >= value {
                        let mut low = value.max(old_range.0);
                        let high = old_range.1;
                        if high < low {
                            low = high;
                        }

                        conditional_previous_ranges.push((low, high));
                    }
                }
            },
            None => {
                for (new_range, _) in previous_ranges {
                    conditional_previous_ranges.push(new_range);
                }
            },
        };

        let mut merged_ranges: Vec<(i64, i64)> = Vec::new();
        while let Some(range1) = conditional_previous_ranges.pop() {
            let mut range_2_position: Option<usize> = None;

            for (i, range2) in conditional_previous_ranges.iter().enumerate() {
                if (range1.0 <= range2.0 && range2.0 <= range1.1)
                    || (range1.0 <= range2.1 && range2.1 <= range1.1)
                    || range1.1 + 1 == range2.0
                    || range2.1 + 1 == range1.0 {
                    range_2_position = Some(i);
                    break;
                }
            }

            if let Some(i) = range_2_position {
                let range2 = conditional_previous_ranges.remove(i);
                let low = range1.0.min(range2.0);
                let high = range1.1.max(range2.1);

                merged_ranges.push((low, high));
            } else {
                merged_ranges.push(range1);
            }
        }

        ranges = merged_ranges;
    }

    let mut result = 0;
    for range in ranges {
        result += range.1 + 1 - range.0;
    }
    result
}

fn part_1(file_name: &str) -> i64 {
    let instructions = read(file_name);
    run(&instructions, 2026)
}

fn part_2(file_name: &str) -> i64 {
    let instructions = read(file_name);
    reverse_run(&instructions, 2026)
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
        assert_eq!(part_1("test1.txt"), 3545);
        assert_eq!(part_1("input.txt"), 5680816);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2("test1.txt"), 40);
        assert_eq!(part_2("input.txt"), 170447164030312);
    }
}
