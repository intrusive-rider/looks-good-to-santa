use std::{
    collections::HashSet,
    ops::{Add, Sub},
};

const TREE: char = '#';

#[derive(Hash, PartialEq, Eq, Debug, Clone, Copy)]
struct TreeLoc {
    row: i32,
    col: i32,
}

impl Add for TreeLoc {
    type Output = TreeLoc;

    fn add(self, other: TreeLoc) -> TreeLoc {
        return TreeLoc {
            row: self.row + other.row,
            col: self.col + other.col,
        };
    }
}

impl Sub for TreeLoc {
    type Output = TreeLoc;

    fn sub(self, other: TreeLoc) -> TreeLoc {
        return TreeLoc {
            row: self.row - other.row,
            col: self.col - other.col,
        };
    }
}

fn main() {
    // Read input
    let input = include_str!("../input/foggy-forest.txt");
    let layout: Vec<&str> = input.trim().lines().collect();

    // List the trees
    let trees: HashSet<TreeLoc> = layout
        .into_iter()
        .enumerate()
        .flat_map(|(row, line)| {
            line.chars()
                .enumerate()
                .filter(|(_, char)| *char == TREE)
                .map(move |(col, _)| TreeLoc {
                    row: row as i32,
                    col: col as i32,
                })
        })
        .collect();

    // Count results
    let mut count_aligned: usize = 0;
    let mut count_all: usize = 0;

    for t1 in &trees {
        for t2 in &trees {
            let diff = *t2 - *t1;
            if diff.row <= 0 || diff.col < 0 {
                continue;
            }

            let rot = TreeLoc {
                row: diff.col,
                col: -diff.row,
            };

            let t1_opp = *t1 + rot;
            let t2_opp = *t2 + rot;

            if trees.contains(&t1_opp) && trees.contains(&t2_opp) {
                if diff.col == 0 {
                    count_aligned += 1;
                }

                count_all += 1;
            }
        }
    }

    println!("Pt. 1 answer: {}", count_aligned);
    println!("Pt. 2 answer: {}", count_all);
}
