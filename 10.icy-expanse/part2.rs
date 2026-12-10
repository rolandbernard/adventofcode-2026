use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    io::{Read, stdin},
};

mod common;

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut prod = 1;
    for board in input.split("\n\n") {
        let (map, robot, shelter) = common::parse_input(board);
        let mut dists = HashMap::new();
        let mut queue = BinaryHeap::new();
        common::insert_state(&robot, 0, &shelter, &mut dists, &mut queue, false);
        while let Some((Reverse(_), dist, mut robot)) = queue.pop() {
            if common::is_solved(&robot, &shelter) {
                prod *= dist;
                break;
            } else if dists[&robot] == dist {
                let orig = robot.clone();
                for [di, dj] in [[0, -1], [0, 1], [-1, 0], [1, 0]] {
                    for r in 0..robot.len() {
                        let [i, j] = orig[r];
                        let [ni, nj] = [i.strict_add_signed(di), j.strict_add_signed(dj)];
                        robot[r] = if map[ni as usize][nj as usize] != '#' {
                            [ni, nj]
                        } else {
                            [i, j]
                        };
                    }
                    common::insert_state(&robot, dist + 1, &shelter, &mut dists, &mut queue, false);
                }
            }
        }
    }
    println!("Result: {prod}");
}
