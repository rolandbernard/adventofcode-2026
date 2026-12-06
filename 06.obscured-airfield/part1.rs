use std::{
    collections::{HashMap, HashSet},
    io::stdin,
};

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
    println!("Result: {}", layout[len / 2][len / 2]);
}
