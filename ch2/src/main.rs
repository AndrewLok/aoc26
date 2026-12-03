use std::collections::HashMap;
use std::env;
use std::fs;

fn main() {
    let pattern = "roygbv";

    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];
    let inp = fs::read_to_string(file_path).expect("File read error.");

    let sum = traverse(pattern, &inp);
    println!(
        "The robot travelled a distance of {}! But it's not enough. Recalculating instructions...",
        sum
    );

    let sorted_inp = recalculate(pattern, &inp);
    println!("\nInstructions recalculated:");
    println!("{}\n\nRetraversing...", sorted_inp);

    let sum = traverse(pattern, &sorted_inp);
    println!("The robot travelled a distance of {}!", sum);
}

fn traverse(pattern: &str, inp: &str) -> i32 {
    let mut pattern_enum = pattern.chars().cycle();
    pattern_enum.next(); // So we don't include the first char in the distance
    let mut sum = 0;
    for c in inp.chars() {
        let mut count = 0;

        if c != '\n' {
            //print!("Travelling to {} -> ", c);
        }
        while c != '\n' {
            count += 1;
            let next_loc = pattern_enum.next();
            //print!("{}, ", next_loc.unwrap());
            if next_loc == Some(c) {
                //println!("Arrived at {} with distance {}", c, count);
                sum += count;
                break;
            }
        }
    }

    return sum;
}

fn recalculate(pattern: &str, inp: &str) -> String {
    let mut occurence_map: HashMap<char, usize> = HashMap::new();
    for c in inp.chars() {
        let mut occurence = 1;
        if occurence_map.contains_key(&c) {
            occurence = occurence_map.get(&c).unwrap() + 1;
        }

        occurence_map.insert(c, occurence);
    }

    // We still need to start at r.
    let pattern_rev: Vec<char> = pattern.chars().rev().collect();
    let mut sorted_pattern: String = String::new();

    sorted_pattern.push(pattern_rev[pattern_rev.len() - 1]);
    for i in 0..(pattern_rev.len() - 1) {
        sorted_pattern.push(pattern_rev[i]);
    }

    let sorted_pattern: Vec<char> = sorted_pattern.chars().collect();

    let mut sorted_inp: String = String::new();
    for c in sorted_pattern {
        print!("{}", c);

        if occurence_map.get(&c) == None {
            continue;
        }
        let occurence = occurence_map.get(&c).unwrap();
        let occurence = *occurence as i32;

        for _i in 0..occurence {
            sorted_inp.push(c);
        }
    }

    return sorted_inp;
}
