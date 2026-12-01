use std::{fs::File, io::Read};

enum Movement {
    Left(i32),
    Right(i32),
}

impl Movement {
    fn rotate(&self, input: i32) -> (i32, i32) {
        match self {
            Movement::Left(distance) => {
                let mut result = input - distance;
                let mut num_passes = 0;
                while result < 0 {
                    result += 100;
                    if (result != 0) && (result != 100) {
                        num_passes += 1;
                    }
                }
                (result, num_passes)
            }
            Movement::Right(distance) => {
                let mut result = input + distance;
                let mut num_passes = 0;
                while result >= 100 {
                    result -= 100;
                    if (result != 0) && (result != 100) {
                        num_passes += 1;
                    }
                }
                (result, num_passes)
            }
        }
    }
}

fn main() {
    let mut num_zeroes = 0;
    let mut current_position = 50;

    let mut file = File::open("input.txt").unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();

    for line in contents.lines() {
        let passes;
        let (direction, distance) = line.split_at(1);
        let distance: i32 = distance.parse().unwrap();
        let movement = match direction {
            "L" => Movement::Left(distance),
            "R" => Movement::Right(distance),
            _ => panic!("Invalid direction"),
        };
        (current_position, passes) = movement.rotate(current_position);

        println!(
            "Movement: {}, Passes: {}, Current: {}",
            line, passes, current_position
        );

        num_zeroes += passes;
        if current_position == 0 {
            num_zeroes += 1;
        }
    }

    println!("Number of zeroes: {}", num_zeroes);
}
