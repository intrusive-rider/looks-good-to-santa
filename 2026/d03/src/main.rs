use std::ops::{Add, Sub};

const TREE: u8 = b'#';

#[derive(Clone, Copy)]
struct Vec2D {
    x: i32,
    y: i32,
}

impl Add for Vec2D {
    type Output = Vec2D;

    fn add(self, other: Vec2D) -> Vec2D {
        return Vec2D {
            x: self.x + other.x,
            y: self.y + other.y,
        };
    }
}

impl Sub for Vec2D {
    type Output = Vec2D;

    fn sub(self, other: Vec2D) -> Vec2D {
        return Vec2D {
            x: self.x - other.x,
            y: self.y - other.y,
        };
    }
}

fn main() {
    // Read input
    let input = include_str!("../input/foggy-forest.txt");
    let layout: Vec<&[u8]> = input.trim().lines().map(str::as_bytes).collect();

    // List the trees
    let trees: Vec<Vec2D> = layout
        .iter()
        .enumerate()
        .flat_map(|(x, line)| {
            line.iter()
                .enumerate()
                .filter(|&(_, &c)| c == TREE)
                .map(move |(y, _)| Vec2D {
                    x: x as i32,
                    y: y as i32,
                })
        })
        .collect();

    // Count results
    let has_tree = |p: Vec2D| {
        p.x >= 0
            && p.y >= 0
            && layout
                .get(p.x as usize)
                .and_then(|row| row.get(p.y as usize))
                == Some(&TREE)
    };

    let mut count_aligned = 0;
    let mut count_all = 0;

    for (i, &t1) in trees.iter().enumerate() {
        for &t2 in &trees[i + 1..] {
            let diff = t2 - t1;
            if diff.x <= 0 || diff.y < 0 {
                continue;
            }

            let rot = Vec2D {
                x: diff.y,
                y: -diff.x,
            };

            if has_tree(t1 + rot) && has_tree(t2 + rot) {
                if diff.y == 0 {
                    count_aligned += 1;
                }
                count_all += 1;
            }
        }
    }

    println!("Pt. 1 answer: {}", count_aligned);
    println!("Pt. 2 answer: {}", count_all);
}
