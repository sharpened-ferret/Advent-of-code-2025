use std::fs;

fn main() {
    task1();
}


fn task1() {
    let input_str = fs::read_to_string("./input").expect("input file should be present and readable");
    let input = input_str.lines();

    let mut total_jolt = 0;

    for line in input {
        let joltages: Vec<u32> = line.chars().map(|c| c.to_digit(10).unwrap()).collect();
        
        let mut tens = 0;
        let mut units = 0;
        for jolt in joltages {
            if units > tens {
                tens = units;
                units = 0;
            }
            if jolt > units {
                units = jolt;
            }
        }
        let highest_jolt = tens * 10 + units;
        total_jolt += highest_jolt;
        println!("highest jolt: {}", highest_jolt);
    }
    println!("total joltage: {}", total_jolt);
}