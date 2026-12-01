use std::{fs::File, io::{BufReader, prelude::*}};

#[derive(Copy, Clone)]
struct Rule {
    first_no: i32,
    second_no: i32,
}

impl Rule {
    pub fn passes(self, print: Vec<i32>) -> bool {
        let mut first_seen = false;
        let mut second_seen_first = false;
        for i in print {
            if i == self.second_no {
                if first_seen {
                    break;
                } else {
                    second_seen_first = true;
                }
            } else if i == self.first_no {
                first_seen = true;
            }
        }
        if first_seen & second_seen_first {
            return false;
        }
        return true;
    }
}

fn create_rules(lines: Vec<String>) -> Vec<Rule> {
    let mut rules: Vec<Rule> = vec![];
    for line in lines {
        let sections: Vec<&str> = line.split("|").collect();
        let first_no: i32 = sections[0].parse().unwrap();
        let second_no: i32 = sections[1].parse().unwrap();
        rules.push(Rule {first_no, second_no})
    }
    rules
}

fn create_prints(lines: Vec<String>) -> Vec<Vec<i32>> {
    let mut prints: Vec<Vec<i32>> = vec![];
    for line in lines {
        let mut new_print: Vec<i32> = vec![];
        let sections: Vec<&str> = line.split(",").collect();
        for sec in sections {
            new_print.push(sec.parse().unwrap());
        }
        prints.push(new_print);
    }
    prints
}

fn main() {
    let mut print_lines: Vec<String> = vec![];
    let mut rule_lines: Vec<String> = vec![];

    let mut total = 0;

    // Open the file and read it into a buffer
    let file = File::open("input.txt").unwrap();
    let reader = BufReader::new(file);

    for line_raw in reader.lines() {
        let line_data = line_raw.unwrap();
        let string = line_data.as_str();
        if string.contains("|") {
            rule_lines.push(string.to_owned());
        } else if string.contains(",") {
            print_lines.push(string.to_owned());
        }
    }

    let prints = create_prints(print_lines);
    let rules = create_rules(rule_lines);

    let mut valid_prints: Vec<Vec<i32>> = vec![];

    for print in prints {
        let mut valid = true;
        for rule in rules.clone() {
            match rule.passes(print.clone()) {
                true => {},
                false => {
                    valid = false;
                    break;
                }
            }
        }
        if valid {
            valid_prints.push(print);
        }
    }

    for print in valid_prints.clone() {
        let index: usize = print.len()/2;
        total += print[index];
    }

    println!("Total: {}", total);
}
