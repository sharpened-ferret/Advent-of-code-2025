use std::fs;

fn main() {
    task1();
    task2();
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

fn task2() {
    let input_str = fs::read_to_string("./input").expect("input file should be present and readable");
    let input = input_str.lines();

    let mut total_jolt = 0;

    for line in input {
        let joltages: Vec<u64> = line.chars().map(|c| c.to_digit(10).unwrap() as u64).collect();
        
        let mut working_joltage = vec![0; 12];
        for jolt in joltages {
            let mut moved = false;
            for i in 0..11 {
                if !moved && working_joltage[i+1] > working_joltage[i] {
                    working_joltage[i] = working_joltage[i+1];
                    working_joltage.remove(i+1);
                    working_joltage.push(0);
                    moved = true;
                }
            }
            
            if jolt > working_joltage[11] {
                working_joltage[11] = jolt;
            }
        }
        working_joltage.reverse();
        let mut highest_jolt: u64 = 0;
        for i in 0..12 {
            highest_jolt = highest_jolt + working_joltage[i] * 10_u64.pow(i.try_into().unwrap());
        }
        total_jolt += highest_jolt;
        println!("highest jolt: {}", highest_jolt);
    }
    println!("total joltage: {}", total_jolt);
}