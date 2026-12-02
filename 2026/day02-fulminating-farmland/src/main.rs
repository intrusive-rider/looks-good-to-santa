const WAYPOINT: &str = "roygbv";

struct CmdEntry {
    cmd: char,
    freq: u32,
}

fn calc_step(cur: usize, target: usize) -> usize {
    return (target + (WAYPOINT.len() - 1) - cur) % WAYPOINT.len() + 1;
}

fn main() {
    // Read input
    let input = include_str!("../input/fulminating-farmland.txt");
    let cmds = input.trim();

    // Pt. 1

    // Count steps
    let mut cur = 0;
    let mut steps = 0;

    for cmd in cmds.chars() {
        let target = match WAYPOINT.find(cmd) {
            Some(target) => target,
            None => continue,
        };

        steps += calc_step(cur, target);
        cur = target;
    }

    println!("Pt. 1 answer: {}", steps);

    // Pt. 2

    const CMD_LONGEST: &str = "rvbgyo";

    // Insert into a `Vec`, then sort (according to `CMD_LONGEST`)
    let mut entries: Vec<CmdEntry> = Vec::new();
    for cmd in cmds.chars() {
        match entries.iter().position(|entry| entry.cmd == cmd) {
            Some(i) => entries[i].freq += 1,
            None => entries.push(CmdEntry { cmd, freq: 1 }),
        };
    }

    entries.sort_by_key(|entry| CMD_LONGEST.find(entry.cmd));

    // Count steps
    cur = 0;
    let mut steps_longest = 0;

    for entry in entries {
        let target = match WAYPOINT.find(entry.cmd) {
            Some(target) => target,
            None => continue,
        };

        for _ in 0..entry.freq {
            steps_longest += calc_step(cur, target);
            cur = target;
        }
    }

    println!("Pt. 2 answer: {}", steps_longest);
}
