use std::fs;
use std::cmp::{max, min, Ord};
use std::fmt;
use regex::Regex;

fn main() {
    task1();
    task2();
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

#[derive(Debug, Ord, PartialOrd, PartialEq, Eq)]
struct Range {
    lower: u64,
    upper: u64,
}

impl fmt::Display for Range {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{}", self.lower, self.upper)
    }
}

fn merge_ranges(r1: &Range, r2: &Range) -> Range {
    Range {lower: min(r1.lower, r1.lower), upper: max(r1.upper, r2.upper)}
}

fn task2() {
    let input_str = fs::read_to_string("./input").expect("input file should be present and readable");
    let lines = input_str.lines();

    let re = Regex::new(r"^\s*$").unwrap();
    let mut ranges: Vec<Range> = vec![];
    let mut fresh_ids = 0;
    for line in lines {
        if re.is_match(&line) {
            break;
        } 
        let start_end: Vec<u64> = line.split("-")
            .map(|val| val.parse::<u64>().expect("Range limits should be numeric")).collect();
        ranges.push(Range {lower: start_end[0], upper: start_end[1]});
    }

    // merges all overlapping ranges
    loop {
        let mut num_merged = 0;

        ranges.sort();
        for i in 0..ranges.len()-1 {
            if ranges[i].upper >= ranges[i+1].lower {
                let new_range = merge_ranges(&ranges[i], &ranges[i+1]);
                ranges.remove(i+1);
                ranges.remove(i);
                ranges.push(new_range);
                num_merged += 1;
                break;
            } 
        }
        if num_merged < 1 {
            break;
        }
    }

    for range in &ranges {
        fresh_ids += (range.upper + 1) - range.lower;
    }
    println!("possible fresh: {}", fresh_ids);
}