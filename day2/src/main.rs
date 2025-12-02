use std::fs;
use fancy_regex::Regex;

fn main() {
    task1();
    task2();
}

fn task1() {
    let input_str = fs::read_to_string("./input").expect("file should exist and be readable");
    let input: Vec<&str> = input_str.trim().split(",").collect();

    let regex = Regex::new(r"^([0-9]*)\1$").unwrap();

    let mut total_invalid = 0;

    for val_range in input {
        println!("val range {:?}", val_range);
        let start_end: Vec<u64> = val_range.split("-")
            .map(|val| val.parse::<u64>().expect("range values should be numeric"))
            .collect();
        let num_invalid: Vec<String>= (start_end[0] .. start_end[1]+1)
            .map(|val| val.to_string())
            .filter(|id| regex.is_match(&id).unwrap())
            .collect();
        for num in num_invalid {
            total_invalid += num.parse::<u64>().expect("value should be numeric");
        }
    }
    println!("total invalid: {}", total_invalid);
}

fn task2() {
    let input_str = fs::read_to_string("./input").expect("file should exist and be readable");
    let input: Vec<&str> = input_str.trim().split(",").collect();

    let regex = Regex::new(r"^([0-9]*)\1+$").unwrap();

    let mut total_invalid = 0;

    for val_range in input {
        println!("val range {:?}", val_range);
        let start_end: Vec<u64> = val_range.split("-")
            .map(|val| val.parse::<u64>().expect("range values should be numeric"))
            .collect();
        let num_invalid: Vec<String>= (start_end[0] .. start_end[1]+1)
            .map(|val| val.to_string())
            .filter(|id| regex.is_match(&id).unwrap())
            .collect();
        for num in num_invalid {
            total_invalid += num.parse::<u64>().expect("value should be numeric");
        }
    }
    println!("total invalid: {}", total_invalid);
}