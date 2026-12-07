use std::{fs::File, io::Read};

fn normal(n: &usize, b: usize) -> usize {
    n*10 + b
}

fn mult(n: &usize, b: usize) -> usize {
    n*b
}

fn div(n: &usize, b: usize) -> usize {
    n.div_euclid(b)
}

fn replace(n: &usize, bx: usize, by: usize) -> usize {
    let chars: Vec<usize> = n.to_string().chars().map(|c| {
        if c.to_digit(10).unwrap() == bx as u32 {
            return by;
        }
        return c.to_digit(10).unwrap() as usize;
    }).rev().collect();
    let mut out = 0;
    for (i, x) in chars.iter().enumerate() {
        out += x*((10 as usize).pow(i as u32));
    }
    out
}

fn oct(n: &usize) -> usize {
    format!("{n:o}").parse().unwrap()
}

fn bck(n: &usize) -> usize {
    let chars: Vec<usize> = n.to_string().chars().map(|c| c.to_string().parse().unwrap()).collect();
    let new_len = chars.len() - 1;
    let mut out = 0;
    for (i, x) in chars.iter().enumerate() {
        if i >= new_len {
            break;
        }
        out += x*((10 as usize).pow(i as u32));
    };
    out
}

fn main() {
    let mut file = File::open("input.txt").unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    let mut keys: Vec<Box<dyn Fn(&usize) -> usize>> = vec![];
    let mut keys_str: Vec<String> = vec![];

    for key in contents.split(' ') {
        let key = key.replace(" ", "").replace('\n', "");
        keys_str.push(key.clone());
        if key.contains("->") {
            let digits: Vec<usize> = key.split("->").map(|s| s.replace("[", "").replace("]", "").parse::<usize>().unwrap()).collect();
            println!("Change {} to {}", digits[0], digits[1]);
            keys.push(Box::new(move |n| replace(n, digits[0], digits[1])))
        } else if key.contains("*") {
            println!("Multiply: {}", key);
            keys.push(Box::new(move |n| mult(n, key.replace("[*", "").replace("]", "").parse().unwrap())))
        } else if key.contains("/") {
            println!("Divide: {}", key);
            keys.push(Box::new(move |n| div(n, key.replace("[/", "").replace("]", "").parse().unwrap())))
        } else if key.contains("oct") {
            println!("Octal: {}", key);
            keys.push(Box::new(move |n| oct(n)))
        } else if key.contains("bksp") {
            println!("Backspace: {}", key);
            keys.push(Box::new(move |n| bck(n)))
        } else {
            println!("Normal {}", key);
            keys.push(Box::new(move |n| normal(n, key.replace("[", "").replace("]", "").parse().unwrap())))
        }
    }

    let mut results: Vec<usize> = vec![];

    let max_char = keys.len() - 1;
    let mut pattern = vec![0];
    let max_disp = 4;
    for key in &keys {
        results.push(key(&0));
    }

    results.sort();
    results.dedup();

    let mut prev_results_len = results.len();
    let mut new_results_len = prev_results_len + 1;

    while prev_results_len < new_results_len {
        prev_results_len = results.len();

        let mut new_results: Vec<usize> = vec![];

        for result in &results {
            for key in &keys {
                let new_val = key(result);
                if new_val < (10 as usize).pow(max_disp) {
                    new_results.push(new_val);
                }
            }
        }

        results.append(&mut new_results);

        results.sort();
        results.dedup();
        new_results_len = results.len();
    }

    let ans: usize = results.iter().sum();
    println!("Answer: {}", ans)
}
