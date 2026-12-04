use std::{
    collections::HashSet,
    ops::{Add, Sub},
};

#[derive(Hash, PartialEq, Eq, Debug, Clone, Copy)]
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
    const TREE: char = '#';

    // Read input
    let input = include_str!("../input/foggy-forest.txt");
    let layout: Vec<&str> = input.trim().lines().collect();

    // List the trees
    let trees: HashSet<Vec2D> = layout
        .into_iter()
        .enumerate()
        .flat_map(|(x, line)| {
            line.chars()
                .enumerate()
                .filter(|(_, char)| *char == TREE)
                .map(move |(y, _)| Vec2D {
                    x: x as i32,
                    y: y as i32,
                })
        })
        .collect();

    // Count results
    let mut count_aligned: usize = 0;
    let mut count_all: usize = 0;

    for t1 in &trees {
        for t2 in &trees {
            let diff = *t2 - *t1;
            if diff.x <= 0 || diff.y < 0 {
                continue;
            }

            let rot = Vec2D {
                x: diff.y,
                y: -diff.x,
            };

            let t1_opp = *t1 + rot;
            let t2_opp = *t2 + rot;

            if trees.contains(&t1_opp) && trees.contains(&t2_opp) {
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
