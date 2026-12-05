use std::cmp::Reverse;

struct IdEntry {
    id: u32,
    freq: u32,
}

fn multiply_top_3<'a>(iter: impl Iterator<Item = &'a IdEntry>) -> u64 {
    return iter.take(3).map(|entry| u64::from(entry.id)).product();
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
    let product_most = multiply_top_3(entries.iter());
    let product_least = multiply_top_3(entries.iter().rev());

    println!("Pt. 1 answer: {}", product_most);
    println!("Pt. 2 answer: {}", product_least);
}
