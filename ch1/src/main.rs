use std::collections::HashMap;
use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];

    let inp = fs::read_to_string(file_path).expect("File read error.");

    let mut ids_count: HashMap<i32, i32> = HashMap::new();

    for id in inp.lines() {
        let id = id.parse().unwrap();
        if !ids_count.contains_key(&id) {
            ids_count.insert(id, 1);
            continue;
        }

        ids_count.insert(id, ids_count[&id] + 1);
    }

    let mut ids_sorted: Vec<(&i32, &i32)> = ids_count.iter().collect();
    ids_sorted.sort_by(|a, b| b.1.cmp(a.1));

    println!(
        "The most frequent ID's are {0}, {1}, and {2}.",
        ids_sorted[0].0, ids_sorted[1].0, ids_sorted[2].0
    );

    let mut ids_reversed: Vec<(&i32, &i32)> = ids_sorted.clone();
    ids_reversed.reverse();

    println!(
        "The least frequent ID's are {0}, {1}, and {2}.",
        ids_reversed[0].0, ids_reversed[1].0, ids_reversed[2].0
    );

    println!(
        "The answer for the most frequent ID's is: {}!",
        ids_sorted[0].0 * ids_sorted[1].0 * ids_sorted[2].0
    );

    println!(
        "The answer for the least frequent ID's is: {}!",
        ids_reversed[0].0 * ids_reversed[1].0 * ids_reversed[2].0
    );
}
