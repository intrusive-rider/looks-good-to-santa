use std::{cmp::Reverse, collections::HashMap};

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

    // Count freqs
    let mut freqs: HashMap<u32, u32> = HashMap::new();
    for id in ids {
        freqs.entry(id).and_modify(|count| *count += 1).or_insert(1);
    }

    // Sort (descending)
    let mut entries: Vec<IdEntry> = freqs
        .into_iter()
        .map(|(id, freq)| IdEntry { id, freq })
        .collect();

    entries.sort_by_key(|entry| (Reverse(entry.freq), entry.id));

    // Get results
    let answer_pt1: u64 = entries
        .iter()
        .take(3)
        .map(|entry| u64::from(entry.id))
        .product();

    let answer_pt2: u64 = entries
        .iter()
        .rev()
        .take(3)
        .map(|entry| u64::from(entry.id))
        .product();

    println!("Pt. 1 answer: {}", answer_pt1);
    println!("Pt. 2 answer: {}", answer_pt2);
}
