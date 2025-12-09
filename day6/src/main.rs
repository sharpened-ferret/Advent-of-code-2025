use std::fs;

fn main() {
    task1();
    task2();
}

fn task1() {
    let input_str = fs::read_to_string("./input").expect("input file should be present and readable");
    let input_lines = input_str.lines();
    let mut num_grid: Vec<Vec<u64>> = vec![];
    let mut operations = vec![];
    for line in input_lines {
        let row: Vec<&str> = line.split_whitespace().collect();

        if row[0] == "+" || row[0] =="*" {
            operations = row;
        } else {
            num_grid.push(
                row.into_iter().map(|s| s.parse::<u64>().expect("Value should be numeric")).collect()
            )
        }
    }

    let mut grand_total = 0;
    for x in 0..num_grid[0].len() {
        let operation = operations[x];
        let mut curr_val = num_grid[0][x];
        for y in 1..num_grid.len() {
            match operation {
                "*" => curr_val *= num_grid[y][x],
                "+" => curr_val += num_grid[y][x],
                _ => panic!("Unknown Operator")
            }
        }
        grand_total += curr_val;
    }
    println!("grand total: {}", grand_total);
}

fn task2() {
    let input_str = fs::read_to_string("./input").expect("input file should be present and readable");
    let input_lines: Vec<&str> = input_str.lines().collect();

    let operations: Vec<&str> = input_lines[input_lines.len()-1].split_whitespace().rev().collect();
    let grid: Vec<Vec<char>> = input_lines[0..input_lines.len()-1].into_iter().map(|s| s.chars().rev().collect()).collect();

    let mut curr_op = 0;
    let mut grand_total = 0;
    let mut subtotal = 0;
    for x in 0..grid[0].len() {
        let mut col: Vec<char> = vec![];
        for y in 0..grid.len() {
            col.push(grid[y][x]);
        }
        let curr_val = col.into_iter().filter(|c| !c.is_whitespace()).collect::<String>();
        if curr_val == "" {
            grand_total += subtotal;
            curr_op += 1;
            if operations[curr_op] == "*" {
                subtotal = 1;
            } else {
                subtotal = 0;
            }
        } else {
            match operations[curr_op] {
                "*" => subtotal *= curr_val.parse::<u64>().expect("Value should be numeric"),
                "+" => subtotal += curr_val.parse::<u64>().expect("Value should be numeric"),
                _ => panic!("Unknown operator")
            }
        }
    }
    grand_total += subtotal;

    println!("grand total: {}", grand_total);
}