use std::{cmp::Reverse, collections::HashMap};

fn multiply_top_3<'a>(iter: impl Iterator<Item = &'a (u32, u32)>) -> u64 {
    return iter.take(3).map(|(id, _)| u64::from(*id)).product();
}

fn main() {
    // Read input
    let input = include_str!("../input/dusty-shed.txt");

    // Poll into a `HashMap`
    let mut counts = HashMap::new();
    for line in input.trim().lines() {
        let id: u32 = line.parse().unwrap();
        *counts.entry(id).or_insert(0) += 1;
    }

    // Insert into a `Vec`, then sort (descending counts)
    let mut counts: Vec<(u32, u32)> = counts.into_iter().collect();
    counts.sort_unstable_by_key(|&(k, v)| (Reverse(v), k));
    
    // Get results
    let product_most = multiply_top_3(counts.iter());
    let product_least = multiply_top_3(counts.iter().rev());

    println!("Pt. 1 answer: {}", product_most);
    println!("Pt. 2 answer: {}", product_least);
}
