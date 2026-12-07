use std::{fs::File, io::Read};

fn squares(matrix: &Vec<Vec<bool>>) -> usize {
    let mut sq = 0;
    let mut y = 0; // line
    while y < matrix.len() {
        let cy = y;
        y += 1;
        let mut x = 0; // index
        while x < matrix[cy].len() {
            let cx = x;
            x += 1;
            if matrix[cy][cx] == false {
                continue;
            }
            let mut dy = 0;
            while dy < matrix.len() - cy {
                let cdy = dy;
                dy += 1;
                let mut dx = 1;
                while dx < matrix[cy].len() - cx {
                    let cdx = dx;
                    dx += 1;

                    if (cx as i32 - cdy as i32) < 0 { continue; }
                    if (cx as i32 + cdx as i32 - cdy as i32) < 0 { continue; }
                    if (cy + cdx + cdy) >= matrix.len() { continue; }
                    if (cx + cdx - cdy) >= matrix[cy].len() { continue; }

                    if matrix[cy+cdy][cx+cdx] == false {
                        continue;
                    }
                    if matrix[cy+cdx][cx-cdy] == false {
                        continue;
                    }
                    if matrix[cy+cdx+cdy][cx+cdx-cdy] == false {
                        continue;
                    }
                    sq += 1;
                }
            }
        }
    }
    sq
}

fn main() {
    let mut sq = 0;
    let mut file = File::open("input.txt").unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    let mut matrix: Vec<Vec<bool>> = vec![];

    for line in contents.lines() {
        let mut new_line: Vec<bool> = vec![];
        for char in line.chars() {
            new_line.push(match char.to_string().as_str() {
                "#" => true,
                _ => false
            });
        }
        matrix.push(new_line);
    }
    sq += squares(&matrix);

    // for (i, _) in matrix.iter().enumerate() {
    //     sq += line_squares(&matrix, i);
    //     println!("Line: {}, squares: {}", i, sq);
    // }

    println!("{}", sq)
}
