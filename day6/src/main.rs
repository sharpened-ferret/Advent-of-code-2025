use std::fs;

fn main() {
    task1();
}

fn task1() {
    let input_str = fs::read_to_string("./input").expect("input file should be present and readable");
    let input_lines = input_str.lines();
    let mut num_grid: Vec<Vec<u64>> = vec![];
    let mut operations = vec![];
    for line in input_lines {
        let row: Vec<&str> = line.split(" ").filter(|s| *s != "").collect();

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