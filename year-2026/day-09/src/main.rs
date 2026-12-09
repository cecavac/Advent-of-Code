use std::fs::File;
use std::io::{BufRead, BufReader};

use std::collections::HashSet;

enum Direction {
    UP,
    DOWN,
    LEFT,
    RIGHT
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

fn get_neighbors(mainboard: &Vec<Vec<char>>, i: usize, j: usize) -> (char, char, char, char) {
    let top: char;
    let bottom: char;
    let left: char;
    let right: char;

    let top_i = i as i32 - 1;
    let bottom_i = i + 1;
    let left_j = j as i32 - 1;
    let right_j = j + 1;

    if top_i < 0 {
        top = '#';
    } else {
        top = mainboard[top_i as usize][j];
    }

    let height = mainboard.len();
    if bottom_i == height {
        bottom = '#';
    } else {
        bottom = mainboard[bottom_i][j];
    }

    if left_j < 0 {
        left = '#';
    } else {
        left = mainboard[i][left_j as usize];
    }

    let width = mainboard[0].len();
    if right_j == width {
        right = '#';
    } else {
        right = mainboard[i][right_j];
    }

    (top, bottom, left, right)
}

fn get_closed(neighbors: (char, char, char, char)) -> (bool, bool, bool, bool) {
    let (top, bottom, left, right) = neighbors;

    let top_closed = top == '#' || top == '-' || top == 'L' || top == 'J';
    let bottom_closed = bottom == '#' || bottom == '-' || bottom == 'F' || bottom == '7';
    let left_closed = left == '#' || left == '|' || left == 'J' || left == '7';
    let right_closed = right == '#' || right == '|' || right == 'F' || right == 'L';

    (top_closed, bottom_closed, left_closed, right_closed)
}

fn get_open(neighbors: (char, char, char, char)) -> (bool, bool, bool, bool) {
    let (top, bottom, left, right) = neighbors;

    let top_open = top == 'F' || top == '7' || top == '|';
    let bottom_open = bottom == 'L' || bottom == 'J' || bottom == '|';
    let left_open = left == 'F' || left == 'L' || left == '-';
    let right_open = right == '7' || right == 'J' || right == '-';

    (top_open, bottom_open, left_open, right_open)
}

fn expand(mainboard: &mut Vec<Vec<char>>) {
    let height = mainboard.len();
    let width = mainboard[0].len();
    let mut changed = true;

    while changed {
        changed = false;

        for i in 0..height {
            for j in 0..width {
                if mainboard[i][j] == '.' {
                    let neighbors = get_neighbors(mainboard, i, j);
                    let (top_closed, bottom_closed, left_closed, right_closed) = get_closed(neighbors);
                    let (top_open, bottom_open, left_open, right_open) = get_open(neighbors);

                    if top_closed && left_closed {
                        mainboard[i][j] = 'F';
                    } else if bottom_closed && left_closed {
                        mainboard[i][j] = 'L';
                    } else if top_closed && right_closed {
                        mainboard[i][j] = '7';
                    } else if bottom_closed && right_closed {
                        mainboard[i][j] = 'J';
                    } else if left_open && right_open {
                        mainboard[i][j] = '-';
                    } else if top_open && bottom_open {
                        mainboard[i][j] = '|';
                    } else if top_closed && bottom_closed {
                        mainboard[i][j] = '-';
                    } else if left_closed && right_closed {
                        mainboard[i][j] = '|';
                    } else if left_open && bottom_open {
                        mainboard[i][j] = '7';
                    } else if right_open && bottom_open {
                        mainboard[i][j] = 'F';
                    } else if left_open && top_open {
                        mainboard[i][j] = 'J';
                    } else if right_open && top_open {
                        mainboard[i][j] = 'L';
                    }

                    changed |= mainboard[i][j] != '.';
                }
            }
        }
    }

}

fn count(mainboard: &Vec<Vec<char>>) -> usize {
    let mut result = 0;

    let height = mainboard.len();
    let width = mainboard[0].len();
    for i in 0..height {
        for j in 0..width {
            let time = match mainboard[i][j] {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            };

            let position = 1 + i + j * 1000;
            result += time * position;
        }
    }

    result
}

fn is_state_invalid(mainboard: &Vec<Vec<char>>) -> bool {
    let height = mainboard.len();
    let width = mainboard[0].len();

    for i in 0..height {
        for j in 0..width {
            let neighbors = get_neighbors(mainboard, i, j);
            let (top_closed, bottom_closed, left_closed, right_closed) = get_closed(neighbors);

            if (mainboard[i][j] == '-' || mainboard[i][j] == 'F' || mainboard[i][j] == 'L') && right_closed {
                return true;
            } else if (mainboard[i][j] == '-' || mainboard[i][j] == '7' || mainboard[i][j] == 'J') && left_closed {
                return true;
            } else if (mainboard[i][j] == '|' || mainboard[i][j] == 'L' || mainboard[i][j] == 'J') && top_closed {
                return true;
            } else if (mainboard[i][j] == '|' || mainboard[i][j] == 'F' || mainboard[i][j] == '7') && bottom_closed {
                return true;
            }
        }
    }

    false
}

fn is_complete(mainboard: &Vec<Vec<char>>) -> bool {
    let height = mainboard.len();
    let width = mainboard[0].len();

    for i in 0..height {
        for j in 0..width {
            if mainboard[i][j] == '.' {
                return false;
            }
        }
    }

    true
}

fn can_visit_all(mainboard: &Vec<Vec<char>>) -> bool {
    let height = mainboard.len();
    let width = mainboard[0].len();
    let mut visited: Vec<Vec<bool>> = vec![vec![false; width]; height];
    let mut start_i: Option<usize> = None;
    let mut start_j: Option<usize> = None;

    for i in 0..height {
        for j in 0..width {
            if mainboard[i][j] == '#' {
                visited[i][j] = true;
            } else if start_i == None {
                start_i = Some(i);
                start_j = Some(j);
            }
        }
    }

    let mut current_i = start_i.unwrap();
    let mut current_j = start_j.unwrap();
    let start = mainboard[current_i][current_j];

    let mut direction: Direction;
    if start == '-' || start == 'F' || start == 'L' {
        direction = Direction::RIGHT;
    } else if start == '|' || start == '7' {
        direction = Direction::DOWN;
    } else if start == 'J' {
        direction = Direction::UP;
    } else {
        panic!("Invalid start selected");
    }

    loop {
        if visited[current_i][current_j] {
            break;
        }
        visited[current_i][current_j] = true;

        match direction {
            Direction::UP => {
                if current_i == 0 {
                    return false;
                }
                current_i -= 1;

                match mainboard[current_i][current_j] {
                    '|' => direction = Direction::UP,
                    '7' => direction = Direction::LEFT,
                    'F' => direction = Direction::RIGHT,
                    _ => return false,
                };
            },
            Direction::DOWN => {
                current_i += 1;
                if current_i == height {
                    return false;
                }

                match mainboard[current_i][current_j] {
                    '|' => direction = Direction::DOWN,
                    'J' => direction = Direction::LEFT,
                    'L' => direction = Direction::RIGHT,
                    _ => return false,
                };
            },
            Direction::LEFT => {
                if current_j == 0 {
                    return false;
                }
                current_j -= 1;

                match mainboard[current_i][current_j] {
                    '-' => direction = Direction::LEFT,
                    'F' => direction = Direction::DOWN,
                    'L' => direction = Direction::UP,
                    _ => return false,
                };
            },
            Direction::RIGHT => {
                current_j += 1;
                if current_j == width {
                    return false;
                }

                match mainboard[current_i][current_j] {
                    '-' => direction = Direction::RIGHT,
                    '7' => direction = Direction::DOWN,
                    'J' => direction = Direction::UP,
                    _ => return false,
                };
            },
        }
    }

    for i in 0..height {
        for j in 0..width {
            if !visited[i][j] {
                return false;
            }
        }
    }

    current_i == start_i.unwrap() && current_j == start_j.unwrap()
}

fn closed_loop(mainboard: &Vec<Vec<char>>) -> bool {
    let height = mainboard.len();
    let width = mainboard[0].len();
    let mut visited = vec![vec![false; width]; height];

    for i in 0..height {
        for j in 0..width {
            if !visited[i][j] && mainboard[i][j] != '#' && mainboard[i][j] != '.' {
                if closed_loop_section(&mainboard, &mut visited, i, j) {
                    return true;
                }
            }
        }
    }

    false
}

fn closed_loop_section(mainboard: &Vec<Vec<char>>, visited: &mut Vec<Vec<bool>>, start_i: usize, start_j: usize) -> bool {
    let height = mainboard.len();
    let width = mainboard[0].len();
    let mut current_i = start_i;
    let mut current_j = start_j;
    let start = mainboard[start_i][start_j];

    let mut direction: Direction;
    if start == '-' || start == 'F' || start == 'L' {
        direction = Direction::RIGHT;
    } else if start == '|' || start == '7' {
        direction = Direction::DOWN;
    } else if start == 'J' {
        direction = Direction::UP;
    } else {
        panic!("Invalid start selected");
    }

    loop {
        if visited[current_i][current_j] {
            break;
        }
        visited[current_i][current_j] = true;

        match direction {
            Direction::UP => {
                if current_i == 0 {
                    return false;
                }
                current_i -= 1;

                match mainboard[current_i][current_j] {
                    '|' => direction = Direction::UP,
                    '7' => direction = Direction::LEFT,
                    'F' => direction = Direction::RIGHT,
                    _ => return false,
                };
            },
            Direction::DOWN => {
                current_i += 1;
                if current_i == height {
                    return false;
                }

                match mainboard[current_i][current_j] {
                    '|' => direction = Direction::DOWN,
                    'J' => direction = Direction::LEFT,
                    'L' => direction = Direction::RIGHT,
                    _ => return false,
                };
            },
            Direction::LEFT => {
                if current_j == 0 {
                    return false;
                }
                current_j -= 1;

                match mainboard[current_i][current_j] {
                    '-' => direction = Direction::LEFT,
                    'F' => direction = Direction::DOWN,
                    'L' => direction = Direction::UP,
                    _ => return false,
                };
            },
            Direction::RIGHT => {
                current_j += 1;
                if current_j == width {
                    return false;
                }

                match mainboard[current_i][current_j] {
                    '-' => direction = Direction::RIGHT,
                    '7' => direction = Direction::DOWN,
                    'J' => direction = Direction::UP,
                    _ => return false,
                };
            },
        }
    }

    start_i == current_i && start_j == current_j
}

fn candidate_sets(mainboard: &Vec<Vec<char>>) -> Vec<Vec<HashSet<char>>> {
    let candidates: [char; 6] = ['F', 'J', 'L',  '7', '-', '|'];
    let height = mainboard.len();
    let width = mainboard[0].len();
    let mut candidate_plan: Vec<Vec<HashSet<char>>> = vec![vec![HashSet::new(); width]; height];

    for i in 0..height {
        for j in 0..width {
            if mainboard[i][j] == '.' {
                for candidate in candidates {
                    let neighbors = get_neighbors(mainboard, i, j);
                    let (top_closed, bottom_closed, left_closed, right_closed) = get_closed(neighbors);
                    let (top_open, bottom_open, left_open, right_open) = get_open(neighbors);

                    if top_open && candidate != '|' && candidate != 'L' && candidate != 'J' {
                        continue;
                    } else if bottom_open && candidate != '|' && candidate != 'F' && candidate != '7' {
                        continue;
                    } else if left_open && candidate != '-' && candidate != '7' && candidate != 'J' {
                        continue;
                    } else if right_open && candidate != '-' && candidate != 'L' && candidate != 'F' {
                        continue;
                    }

                    if top_closed && candidate != '-' && candidate != 'F' && candidate != '7' {
                        continue;
                    } else if bottom_closed && candidate != '-' && candidate != 'L' && candidate != 'J' {
                        continue;
                    } else if left_closed && candidate != '|' && candidate != 'F' && candidate != 'L' {
                        continue;
                    } else if right_closed && candidate != '|' && candidate != '7' && candidate != 'J' {
                        continue;
                    }

                    candidate_plan[i][j].insert(candidate);
                }
            }
        }
    }

    candidate_plan
}

fn speculative_expand(mainboard: &Vec<Vec<char>>) -> Option<Vec<Vec<char>>> {
    let height = mainboard.len();
    let width = mainboard[0].len();
    let candidate_sets = candidate_sets(&mainboard);
    let mut sorted_set_indices: Vec<(usize, usize)> = Vec::new();

    for i in 0..height {
        for j in 0..width {
            if candidate_sets[i][j].len() > 0 {
                sorted_set_indices.push((i, j));
            }

            // Invalid state
            if candidate_sets[i][j].len() == 0 && mainboard[i][j] == '.' {
                return None
            }
        }
    }
    sorted_set_indices.sort_by_key(|&(i, j)| candidate_sets[i][j].len());

    for (i, j) in sorted_set_indices {
        for candidate in &candidate_sets[i][j] {
            let mut new_mainboard = mainboard.clone();
            new_mainboard[i][j] = *candidate;

            if is_state_invalid(&new_mainboard) {
                continue;
            }
            expand(&mut new_mainboard);
            if is_state_invalid(&new_mainboard) {
                continue;
            }

            if is_complete(&new_mainboard) && can_visit_all(&new_mainboard) {
                return Some(new_mainboard);
            }

            if closed_loop(&new_mainboard) {
                continue;
            }

            if let Some(result) = speculative_expand(&mut new_mainboard) {
                return Some(result);
            }
        }
        return None
    }

    None
}

fn part_1(file_name: &str) -> usize {
    let mut mainboard = read(file_name);
    expand(&mut mainboard);
    count(&mainboard)
}

fn part_2(file_name: &str) -> usize {
    let mut mainboard = read(file_name);
    expand(&mut mainboard);
    let new_mainboard = speculative_expand(&mainboard).unwrap();
    count(&new_mainboard)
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
        assert_eq!(part_1("test1.txt"), 290521);
        assert_eq!(part_1("test2.txt"), 1853455);
        assert_eq!(part_1("input.txt"), 8028130631);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2("test2.txt"), 2663193);
        assert_eq!(part_2("input.txt"), 8719082546);
    }
}
