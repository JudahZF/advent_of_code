use std::{fs::File, io::Read};

/// Shortest repeating pattern that matches every known cell.
/// Unknown cells (`?`) do not constrain a slot. An unused slot stays `r`.
fn fits(cells: &[u8], len: usize) -> Option<Vec<u8>> {
    let mut pattern = vec![b'r'; len];
    let mut seen = vec![false; len];
    for (i, &cell) in cells.iter().enumerate() {
        if cell == b'?' {
            continue;
        }
        let slot = i % len;
        if seen[slot] && pattern[slot] != cell {
            return None;
        }
        pattern[slot] = cell;
        seen[slot] = true;
    }
    Some(pattern)
}

fn shortest_pattern(cells: &[u8]) -> Vec<u8> {
    (1..=cells.len())
        .find_map(|len| fits(cells, len))
        .expect("the input itself is always a valid pattern")
}

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    let mut file = File::open(path).unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    let cells: Vec<u8> = contents.bytes().filter(|b| *b != b'\n').collect();
    let pattern = shortest_pattern(&cells);
    println!("{}", String::from_utf8(pattern).unwrap().len());
}
