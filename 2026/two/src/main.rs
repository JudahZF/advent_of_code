use std::{fs::File, io::Read};

fn main() {
    let pattern = vec!("r", "o", "y", "g", "b", "v");
    let mut current_pos = pattern[0];
    let mut file = File::open("input.txt").unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();

    let mut num_r = 0;
    let mut num_o = 0;
    let mut num_y = 0;
    let mut num_g = 0;
    let mut num_b = 0;
    let mut num_v = 0;

    for line in contents.lines() {
    for char in line.chars() {
            match char.to_string().as_str() {
                "r" => num_r += 1,
                "o" => num_o += 1,
                "y" => num_y += 1,
                "g" => num_g += 1,
                "b" => num_b += 1,
                "v" => num_v += 1,
                _ => {}
            }
        }
    }

    let mut new_chars = vec!["r"; num_r];
    new_chars.append(&mut vec!["v"; num_v]);
    new_chars.append(&mut vec!["b"; num_b]);
    new_chars.append(&mut vec!["g"; num_g]);
    new_chars.append(&mut vec!["y"; num_y]);
    new_chars.append(&mut vec!["o"; num_o]);
    println!("New chars: {:?}", new_chars);

    let mut distance: i32 = 0;

    for char in new_chars {
        let index = pattern.iter().position(|c| *c == current_pos).unwrap();
        let target_index = pattern.iter().position(|c| *c == char).unwrap();
        let mut diff: i32 = target_index as i32 - index as i32;
        if diff < 1 {
            diff += pattern.len() as i32;
        }
        distance += diff;
        current_pos = pattern[target_index];
    }
    println!("Distance: {}", distance)
}
