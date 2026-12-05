const WILD: u8 = b'?';

fn fits(bcode: &str, min: usize) -> bool {
    let mut rep = vec![WILD; min];
    for (i, c) in bcode.bytes().enumerate() {
        if rep[i % min] == WILD {
            rep[i % min] = c;
        }
        if c != WILD && rep[i % min] != WILD && rep[i % min] != c {
            return false;
        }
    }
    return true;
}

fn min_instr(bcode: &str) -> usize {
    let mut range = 1..=bcode.len();
    return range.find(|&min| fits(bcode, min)).unwrap_or(0);
}

fn main() {
    let input = include_str!("../input/perilous-pier.txt");

    let bcodes = input.trim().lines();
    let bcode_mega: String = bcodes.clone().collect();

    let total: usize = bcodes.map(|bcode| min_instr(bcode)).sum();
    let total_mega = min_instr(&bcode_mega);

    println!("Pt. 1 answer: {}", total);
    println!("Pt. 2 answer: {}", total_mega);
}
