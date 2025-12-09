use std::fs;
use regex::Regex;

fn main() {
    task1();
}

fn task1() {
    let input_str = fs::read_to_string("./input").expect("input file should be present and readable");
    let lines = input_str.lines();

    let re = Regex::new(r"^\s*$").unwrap();
    let mut ranges: Vec<Vec<u64>> = vec![];
    let mut ids: Vec<u64> = vec![];
    let mut id_section = false;
    for line in lines {
        if re.is_match(&line) {
            id_section = true;
        } else {
            if id_section {
                ids.push(
                    line.parse::<u64>().expect("IDs should be numeric")
                );
            } else {
                let start_end = line.split("-")
                    .map(|val| val.parse::<u64>().expect("Range limits should be numeric")).collect();
                ranges.push(start_end);
            }
        }    
    }

    let mut total_fresh = 0;
    for id in ids {
        let mut fresh = false;
        for i in 0..ranges.len() {
                if id >= ranges[i][0] && id <= ranges[i][1] {
                    fresh = true;
                    break;
                }
        }
        if fresh {
            total_fresh += 1;
        }
    }
    println!("total fresh: {}", total_fresh);
}
