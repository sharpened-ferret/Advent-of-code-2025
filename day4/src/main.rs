use std::fs;

fn main() {
    task1();
    task2();
}

fn parse(path: &str) -> Vec<Vec<bool>> {
    let input_str = fs::read_to_string(path).expect("input file should be present and readable");
    let input_lines = input_str.lines();
    let mut input: Vec<Vec<bool>> = vec![];

    for line in input_lines {
        let mut row: Vec<bool> = vec![];
        for pos in line.chars() {
            if pos == '.' {
                row.push(false);
            } else {
                row.push(true);
            }
        }
        input.push(row);
    }
    return input;
}

fn check_pos(grid: &Vec<Vec<bool>>, x: i32, y:i32) -> bool {
    let adj: Vec<Vec<i32>> = vec![vec![x-1, y], vec![x+1, y], vec![x-1, y-1], vec![x+1, y+1], vec![x, y+1], vec![x, y-1], vec![x+1, y-1], vec![x-1, y+1]];
    let grid_size = grid.len() as i32;
    let valid_adj: Vec<Vec<i32>> = adj.into_iter()
        .filter(|a| a[0] >= 0 && a[1] >= 0 && a[0] < grid_size && a[1] < grid_size)
        .collect();
    let mut total_adj = 0;

    for pos in valid_adj {
        if grid[pos[1] as usize][pos[0] as usize] {
            total_adj += 1;
        }
    }
    
    if total_adj < 4 {
        return true;
    } else {
        return false;
    }
}

fn task1() {
    let input = parse("./input");
    let mut num_accessible = 0;

    for y in 0..input.len() {
        for x in 0..input[0].len() {
            if input[y][x] && check_pos(&input, x as i32, y as i32) {
                num_accessible += 1;
            }
        }
    }
    println!("num accessible: {}", num_accessible);
}

fn task2() {
    let mut input = parse("./input");
    let mut total_removed = 0;
    loop {
        let mut num_removed = 0;

        for y in 0..input.len() {
            for x in 0..input[0].len() {
                if input[y][x] && check_pos(&input, x as i32, y as i32) {
                    input[y][x] = false;
                    num_removed += 1;
                }
            }
        }
        total_removed += num_removed;
        if num_removed < 1 {
            break;
        }
    }
    println!("num removed: {}", total_removed);
}