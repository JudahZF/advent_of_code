fn normal(n: usize, b: usize) -> usize {
    n*10 + b
}

fn mult(n: usize, b: usize) -> usize {
    n*b
}

fn div(n: usize, b: usize) -> usize {
    n.div_euclid(b)
}

fn replace(n: usize, b: usize) -> usize {
    let chars: Vec<usize> = n.to_string().chars().map(|c| {
        if c.to_digit(10).unwrap() == b as u32 {
            return b;
        }
        return c.to_digit(10).unwrap() as usize;
    }).collect();
    let mut out = 0;
    for (i, x) in chars.iter().enumerate() {
        out += x*((10 as usize).pow(i as u32));
    }
    out
}

fn oct(n: usize) -> usize {
    format!("{n:o}").parse().unwrap()
}

fn bck(n: usize) -> usize {
    n.div_euclid(10)
}

fn main() {
    let mut keys: Vec<Box<dyn Fn(usize) -> usize>> = vec![];
    let mut x = 0;
    while x <= 9 {
        keys.push(Box::new(move |n| normal(n, x.clone())));
        keys.push(Box::new(move |n| mult(n, x.clone())));
        keys.push(Box::new(move |n| div(n, x.clone())));
        keys.push(Box::new(move |n| replace(n, x.clone())));
        x += 1;
    }
    keys.push(Box::new(oct));
    keys.push(Box::new(bck));

    let mut results: Vec<usize> = vec![];

    
}
