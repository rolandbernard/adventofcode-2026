use std::{
    collections::{HashMap, HashSet},
    io::stdin,
};

fn rotate_layout(layout: &mut [Vec<u32>]) {
    let copy = layout.to_vec();
    for x in 0..layout.len() {
        for y in 0..layout.len() {
            layout[x][y] = copy[layout.len() - 1 - y][x]
        }
    }
}

fn flip_layout(layout: &mut [Vec<u32>]) {
    for row in layout {
        row.reverse();
    }
}

fn find_node(id: u32, layout: &[Vec<u32>]) -> Option<[i32; 2]> {
    for (x, row) in layout.iter().enumerate() {
        for (y, v) in row.iter().enumerate() {
            if *v == id {
                return Some([x as i32, y as i32]);
            }
        }
    }
    None
}

fn main() {
    let mut con = HashMap::new();
    for line in stdin().lines().map(Result::unwrap) {
        let (a, bs) = line.split_once("-").unwrap();
        let a = a.parse::<u32>().unwrap();
        for b in bs.split(",") {
            let b = b.parse::<u32>().unwrap();
            con.entry(a).or_insert(HashSet::new()).insert(b);
            con.entry(b).or_insert(HashSet::new()).insert(a);
        }
    }
    let len = con.len().isqrt();
    let mut layout = vec![vec![0; len]; len];
    let mut current = *con.iter().find(|(_, v)| v.len() == 2).unwrap().0;
    let mut used = HashSet::new();
    layout[0][0] = current;
    used.insert(current);
    for i in 1..len {
        current = *con[&current]
            .iter()
            .find(|v| !used.contains(v) && con[v].len() <= 3)
            .unwrap();
        layout[0][i] = current;
        used.insert(current);
    }
    for i in 1..len {
        current = *con[&current]
            .iter()
            .find(|v| !used.contains(v) && con[v].len() <= 3)
            .unwrap();
        layout[i][len - 1] = current;
        used.insert(current);
    }
    for i in (0..len - 1).rev() {
        current = *con[&current]
            .iter()
            .find(|v| !used.contains(v) && con[v].len() <= 3)
            .unwrap();
        layout[len - 1][i] = current;
        used.insert(current);
    }
    for i in (1..len - 1).rev() {
        current = *con[&current]
            .iter()
            .find(|v| !used.contains(v) && con[v].len() <= 3)
            .unwrap();
        layout[i][0] = current;
        used.insert(current);
    }
    for x in 1..len - 1 {
        for y in 1..len - 1 {
            let insert = *con[&layout[x - 1][y]]
                .iter()
                .find(|v| !used.contains(v) && con[&layout[x][y - 1]].contains(v))
                .unwrap();
            layout[x][y] = insert;
            used.insert(insert);
        }
    }
    const TARGET: u32 = 2026;
    const LOC1: [i32; 2] = [47, 30];
    const LOC2: [i32; 2] = [29, 59];
    const LOC3: [i32; 2] = [56, 35];
    let [dx, dy] = 'outer: loop {
        for _ in 0..4 {
            let [x1, y1] = find_node(1, &layout).unwrap();
            let [x2, y2] = find_node(2, &layout).unwrap();
            let [x3, y3] = find_node(3, &layout).unwrap();
            let [dx, dy] = [LOC1[0] - x1, LOC1[1] - y1];
            if [x2 + dx, y2 + dy] == LOC2 && [x3 + dx, y3 + dy] == LOC3 {
                break 'outer [dx, dy];
            }
            rotate_layout(&mut layout);
        }
        flip_layout(&mut layout);
    };
    println!("{layout:?}");
    let [x, y] = find_node(TARGET, &layout).unwrap();
    println!("Result: {},{}", x + dx, y + dy);
}
