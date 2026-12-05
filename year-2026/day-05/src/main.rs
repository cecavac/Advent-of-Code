use std::fs;
use std::collections::HashSet;

enum Button {
    Append(u64),
    Mul(u64),
    Div(u64),
    Replace(String, String),
    Oct,
    Backspace,
}

fn read(file_name: &str) -> Vec<Button> {
    let mut buttons: Vec<Button> = Vec::new();

    let mut input = fs::read_to_string(file_name).unwrap();
    input = input.replace("[", "");
    input = input.replace("]", "");
    let elements = input.split(" ");

    for element in elements {
        let button = match element {
            "oct" => Button::Oct,
            "bksp" => Button::Backspace,
            s if s.contains("*") => {
                let digits = s.replace("*", "");
                let number = digits.parse::<u64>().unwrap();
                Button::Mul(number)
            },
            s if s.contains("/") => {
                let digits = s.replace("/", "");
                let number = digits.parse::<u64>().unwrap();
                Button::Div(number)
            },
            s if s.contains("->") => {
                let mut digits = s.split("->");
                let left = digits.next().unwrap();
                let right = digits.next().unwrap();
                Button::Replace(left.into(), right.into())
            },
            _ => {
                let number = element.parse::<u64>().unwrap();
                Button::Append(number)
            },
        };

        buttons.push(button);
    }
    buttons
}

fn process(number: u64, button: &Button) -> u64 {
    match button {
        Button::Append(value) => number * 10 + value,
        Button::Mul(value) => number * value,
        Button::Div(value) => number / value,
        Button::Replace(left, right) => {
            let data = number.to_string().replace(left, right);
            data.parse::<u64>().unwrap()
        },
        Button::Oct => {
            format!("{number:o}").parse::<u64>().unwrap()
        },
        Button::Backspace => number / 10,
    }
}

fn solve(file_name: &str, short: bool) -> u64 {
    let buttons = read(file_name);
    let mut numbers: HashSet<u64> = HashSet::new();
    numbers.insert(0);

    let mut i = 0;
    loop {
        let count = &numbers.len();

        let mut new_numbers: HashSet<u64> = HashSet::new();
        for number in &numbers {
            for button in &buttons {
                let new_number = process(*number, button);
                if new_number < 10000 {
                    new_numbers.insert(new_number);
                }
            }
        }
        numbers.extend(new_numbers);

        i += 1;
        if count == &numbers.len() || (short && i == 3) {
            break;
        }
    }

    numbers.iter().sum()
}

fn part_1(file_name: &str) -> u64 {
    solve(&file_name, true)
}

fn part_2(file_name: &str) -> u64 {
    solve(&file_name, false)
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
        assert_eq!(part_1("test1.txt"), 4268);
        assert_eq!(part_1("input.txt"), 22118);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2("test1.txt"), 35332647);
        assert_eq!(part_2("input.txt"), 43595896);
    }
}
