use std::collections::HashMap;
use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];
    let inp = fs::read_to_string(file_path).expect("File read error.");

    // Converts the input into a coordinate system containing and (x, y) key and a value of the char.
    let mut coordinate_map: HashMap<(i32, i32), char> = HashMap::new();

    // These variables will contain the max x and y coordinates after the following loop.
    let mut y = 0;
    let mut x = 0;
    for row in inp.lines() {
        x = 0;
        for c in row.chars() {
            coordinate_map.insert((x, y), c);
            x = x + 1;
        }

        y = y + 1;
    }

    // For each y, how many unique pairs of trees are there, and where are they?
    // In form HashMap<(x1, x2), Vec<occuring>> where occuring is the y coordinates the pairs occur at.
    let mut tree_pairs: HashMap<(i32, i32), Vec<i32>> = HashMap::new();
    for y1 in 0..y {
        for x1 in 0..x {
            if coordinate_map[&(x1, y1)] != '#' {
                continue;
            }

            for x2 in (x1 + 1)..x {
                if coordinate_map[&(x2, y1)] == '#' {
                    let mut y_vec: Vec<i32> = Vec::new();
                    if tree_pairs.contains_key(&(x1, x2)) {
                        y_vec = tree_pairs.get(&(x1, x2)).unwrap().clone();
                    }
                    y_vec.push(y1);

                    tree_pairs.insert((x1, x2), y_vec);
                }
            }
        }
    }

    let mut count = 0;
    for ((x1, x2), y_vec) in tree_pairs {
        // No squares for these pairs
        if y_vec.len() == 1 {
            continue;
        }

        let x_dist = x2 - x1;

        println!(
            "Pairs {}, {} are in y coordinates {:?}\nThe distance between them is {}.",
            x1, x2, y_vec, x_dist
        );

        for i in 0..y_vec.len() {
            for j in i..y_vec.len() {
                let y_dist = y_vec[j] - y_vec[i];
                if x_dist == y_dist as i32 {
                    println!(
                        "Found a square with pairs x({}, {}) and at y {} and {}.",
                        x1, x2, i, j
                    );
                    count = count + 1;
                }
            }
        }
    }

    println!("There are {} squares!", count)
}
