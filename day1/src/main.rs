use std::fs;

fn main() {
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
