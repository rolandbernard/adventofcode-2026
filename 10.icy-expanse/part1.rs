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
        common::insert_state(&robot, 0, &shelter, &mut dists, &mut queue, true);
        while let Some((Reverse(_), dist, mut robot)) = queue.pop() {
            if common::is_solved(&robot, &shelter) {
                prod *= dist;
                break;
            } else if dists[&robot] == dist {
                let (r, [i, j]) = (robot.iter().copied().enumerate())
                    .find(|&(_, [i, j])| shelter[i as usize][j as usize] != 0)
                    .unwrap();
                for [di, dj] in [[0, -1], [0, 1], [-1, 0], [1, 0]] {
                    let [ni, nj] = [i.strict_add_signed(di), j.strict_add_signed(dj)];
                    if map[ni as usize][nj as usize] != '#' {
                        robot[r] = [ni, nj];
                    }
                    common::insert_state(&robot, dist + 1, &shelter, &mut dists, &mut queue, true);
                    robot[r] = [i, j];
                }
            }
        }
    }
    println!("Result: {prod}");
}
