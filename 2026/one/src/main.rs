use std::{cmp::Ordering, fs::File, io::Read};

#[derive(Eq, PartialEq, Debug)]
struct Data {
    num: i32,
    count: i32
}

impl Ord for Data {
    fn cmp(&self, other: &Self) -> Ordering {
        self.count.cmp(&other.count)
    }
}

impl PartialOrd for Data {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn main() {
    let mut top_ids = vec![];
    let mut top_count = vec![];

    let mut file = File::open("input.txt").unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();

    for line in contents.lines() {
        let num: i32 = line.parse::<i32>().unwrap();
        if top_ids.contains(&num) {
            top_count[top_ids.iter().position(|&r| r == num).unwrap()] += 1;
        } else {
            top_ids.push(num);
            top_count.push(1);
        }
    }

    let mut top_data: Vec<Data> = top_ids.iter().map(|id| {
        return Data {num: id.clone(), count: top_count[top_ids.iter().position(|&r| r == id.clone()).unwrap()]}
    }).collect();

    top_data.sort();
    println!("Least common result: {}", top_data[0].num*top_data[1].num*top_data[2].num);
    top_data.reverse();
    println!("Most common result: {}", top_data[0].num*top_data[1].num*top_data[2].num);
}
