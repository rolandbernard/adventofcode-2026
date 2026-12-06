use crate::common::parse_input;

mod common;

const TARGET: u32 = 2026;
const LOC1: [i32; 2] = [47, 30];
const LOC2: [i32; 2] = [29, 59];
const LOC3: [i32; 2] = [56, 35];

fn find_node(id: u32, map: &[Vec<u32>]) -> [i32; 2] {
    for (x, row) in map.iter().enumerate() {
        for (y, v) in row.iter().enumerate() {
            if *v == id {
                return [x as i32, y as i32];
            }
        }
    }
    unreachable!()
}

fn main() {
    let mut map = parse_input();
    let [dx, dy] = 'outer: loop {
        for _ in 0..4 {
            let [x1, y1] = find_node(1, &map);
            let [x2, y2] = find_node(2, &map);
            let [x3, y3] = find_node(3, &map);
            let [dx, dy] = [LOC1[0] - x1, LOC1[1] - y1];
            if [x2 + dx, y2 + dy] == LOC2 && [x3 + dx, y3 + dy] == LOC3 {
                break 'outer [dx, dy];
            }
            let copy = map.to_vec();
            for x in 0..map.len() {
                for y in 0..map.len() {
                    map[x][y] = copy[map.len() - 1 - y][x]
                }
            }
        }
        for row in &mut map {
            row.reverse();
        }
    };
    let [x, y] = find_node(TARGET, &map);
    println!("Result: {},{}", x + dx, y + dy);
}
