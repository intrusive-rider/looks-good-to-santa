const WAYPOINT: &[u8] = b"roygbv";
const CMD_LONGEST: &[u8] = b"rvbgyo";

fn calc_step(cur: usize, target: usize) -> usize {
    return (target + (WAYPOINT.len() - 1) - cur) % WAYPOINT.len() + 1;
}

fn main() {
    // Read input
    let input = include_str!("../input/fulminating-farmland.txt");
    let targets = input.trim();

    // Pt. 1
    let mut cur = 0;
    let mut steps = 0;
    let mut counts = [0; WAYPOINT.len()];

    for target in targets
        .bytes()
        .filter_map(|t| WAYPOINT.iter().position(|&w| t == w))
    {
        steps += calc_step(cur, target);
        cur = target;
        counts[target] += 1;
    }

    // Pt. 2
    cur = 0;
    let mut steps_longest = 0;

    for target in CMD_LONGEST
        .iter()
        .filter_map(|&t| WAYPOINT.iter().position(|&w| t == w))
    {
        if counts[target] <= 0 {
            continue;
        }

        steps_longest += calc_step(cur, target) + (counts[target] - 1) * WAYPOINT.len();
        cur = target;
    }

    println!("Pt. 1 answer: {}", steps);
    println!("Pt. 2 answer: {}", steps_longest);
}
