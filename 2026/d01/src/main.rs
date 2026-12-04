use std::cmp::Reverse;

struct IdEntry {
    id: u32,
    freq: u32,
}

fn main() {
    // Read input
    let input = include_str!("../input/dusty-shed.txt");
    let ids: Vec<u32> = input
        .trim()
        .lines()
        .map(|line| line.parse().unwrap())
        .collect();

    // Insert into a `Vec`, then sort (descending ID)
    let mut entries: Vec<IdEntry> = Vec::new();
    for id in ids {
        match entries.iter().position(|entry| entry.id == id) {
            Some(i) => entries[i].freq += 1,
            None => entries.push(IdEntry { id, freq: 1 }),
        }
    }

    entries.sort_by_key(|entry| (Reverse(entry.freq), entry.id));
    
    // Get results
    let top_3_most: u64 = entries
        .iter()
        .take(3)
        .map(|entry| u64::from(entry.id))
        .product();

    let top_3_least: u64 = entries
        .iter()
        .rev()
        .take(3)
        .map(|entry| u64::from(entry.id))
        .product();

    println!("Pt. 1 answer: {}", top_3_most);
    println!("Pt. 2 answer: {}", top_3_least);
}
