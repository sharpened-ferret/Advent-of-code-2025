use std::fs;

fn main() {
    task1();
    task2();
}


fn task1() {
    let input_str = fs::read_to_string("./input").expect("input file should be present and readable");
    let input = input_str.lines();
    let mut pos = 50;
    let mut zero_count = 0;

    for line in input {
        let change_val = line[1..].parse::<i32>().unwrap();
        if &line[..1] == "R" {
            pos = (pos + change_val) % 100;
        }
        else {
            // Rust implements remainder, rather than modulo, so we need to handle subtraction differently
            pos = (pos - change_val).rem_euclid(100);
        }
        if pos == 0 {
            zero_count += 1;
        }
        println!("dial pos {}", pos);
    }
    println!("zero count: {}", zero_count);
}

fn task2() {
    let input_str = fs::read_to_string("./input").expect("input file should be present and readable");
    let input = input_str.lines();
    let mut pos = 50;
    let mut zero_count = 0;

    for line in input {
        let zero_start = (pos == 0);

        let change_val = line[1..].parse::<i32>().unwrap();
        match &line[..1] {
            "R" => pos += change_val,
            "L" => pos -= change_val,
            _ => panic!("Invalid direction")
        };
        if pos >= 100 {
            zero_count += (pos/100);
        } else if pos <= 0 {
            zero_count += (pos/100).abs() + 1;

            // Corrects for double-counting when starting on zero
            if zero_start {
                zero_count -= 1;
            }
        }
        pos = pos.rem_euclid(100);
        println!("pos {}", pos);
    }
    println!("zero count: {}", zero_count);
}