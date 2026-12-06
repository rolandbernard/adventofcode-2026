use std::{
    collections::{HashMap, HashSet},
    io::stdin,
};

fn find_next_edge(from: u32, used: &mut HashSet<u32>, con: &HashMap<u32, HashSet<u32>>) -> u32 {
    let next = *con[&from]
        .iter()
        .find(|v| !used.contains(v) && con[v].len() <= 3)
        .unwrap();
    used.insert(next);
    next
}

pub fn parse_input() -> Vec<Vec<u32>> {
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
    layout[0][len - 1] = current;
    used.insert(current);
    for i in (0..len - 1).rev() {
        current = find_next_edge(current, &mut used, &con);
        layout[0][i] = current;
    }
    for i in 1..len {
        current = find_next_edge(current, &mut used, &con);
        layout[i][0] = current;
    }
    for x in 1..len {
        for y in 1..len {
            let insert = *con[&layout[x - 1][y]]
                .iter()
                .find(|v| !used.contains(v) && con[&layout[x][y - 1]].contains(v))
                .unwrap();
            used.insert(insert);
            layout[x][y] = insert;
        }
    }
    layout
}
