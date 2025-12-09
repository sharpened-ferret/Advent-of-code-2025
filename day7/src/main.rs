use std::fs;

fn main() {
    let input_str = fs::read_to_string("./input").expect("input file should be present and readable");
    let mut lines = input_str.lines();

    let start_row: Vec<char> = lines.next().expect("Input should have at least on line").chars().collect();
    let width = start_row.len();
    let mut curr_beams = vec![false; width];
    curr_beams[
        start_row.iter().position(|s| *s == 'S').expect("First row should contain 'S'")
    ] = true;

    let mut split_count = 0;
    for line in lines {
        let curr_row: Vec<char> = line.chars().collect();
        let mut new_beams = vec![false; width];

        for x in 0..curr_beams.len() {
            if curr_beams[x] {
                if curr_row[x] == '^' {
                    split_count += 1;
                    if x > 0 {
                        new_beams[x-1] = true;
                    }
                    if x < width-1 {
                        new_beams[x+1] = true;
                    }
                } else{
                    new_beams[x] = true;
                }
            }
        } 
        curr_beams = new_beams;
    }
    println!("split count: {}", split_count);
}
