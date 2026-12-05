const WILD: u8 = b'?';

fn fits(bcode: &[u8], min: usize) -> bool {
    for r in 0..min {
        let mut expected = WILD;
        for &c in bcode[r..].iter().step_by(min) {
            if c == WILD {
                continue;
            }
            
            if expected == WILD {
                expected = c;
            } else if c != expected {
                return false;
            }
        }
    }
    return true;
}

fn min_instr(bcode: &[u8]) -> usize {
    return (1..=bcode.len()).find(|&min| fits(bcode, min)).unwrap_or(0);
}

fn main() {
    let input = include_str!("../input/perilous-pier.txt");

    let bcodes = input.trim().lines();
    let bcode_mega: String = bcodes.clone().collect();

    let total: usize = bcodes.map(|bcode| min_instr(bcode.as_bytes())).sum();
    let total_mega = min_instr(bcode_mega.as_bytes());

    println!("Pt. 1 answer: {}", total);
    println!("Pt. 2 answer: {}", total_mega);
}
