use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    io::{Read, stdin},
    iter,
};

fn solve_map_entry(
    start: [usize; 2],
    map: &[Vec<char>],
    tile: usize,
    tiles: &HashMap<char, HashMap<[usize; 2], Vec<([usize; 2], usize)>>>,
) -> Vec<([usize; 2], usize)> {
    let size = map.len() * tile;
    let mut dists = HashMap::from([(start, 0)]);
    let mut queue = BinaryHeap::from([(Reverse(0), start)]);
    while let Some((Reverse(dist), [i, j])) = queue.pop() {
        if dists[&[i, j]] == dist {
            let [li, lj] = [i / tile, j / tile];
            let [si, sj] = [i % tile, j % tile];
            let mut new_pos = Vec::new();
            for ([si, sj], steps) in &tiles[&map[li][lj]][&[si, sj]] {
                new_pos.push(([li * tile + si, lj * tile + sj], dist + steps));
            }
            if si == 0 && i != 0 {
                new_pos.push(([i - 1, j], dist + 1));
            }
            if si == tile - 1 && i != size - 1 {
                new_pos.push(([i + 1, j], dist + 1));
            }
            if sj == 0 && j != 0 {
                new_pos.push(([i, j - 1], dist + 1));
            }
            if sj == tile - 1 && j != size - 1 {
                new_pos.push(([i, j + 1], dist + 1));
            }
            for ([i, j], dist) in new_pos {
                let [li, lj] = [i / tile, j / tile];
                let [si, sj] = [i % tile, j % tile];
                if tiles[&map[li][lj]].contains_key(&[si, sj]) {
                    let entry = dists.entry([i, j]).or_insert(usize::MAX);
                    if dist < *entry {
                        *entry = dist;
                        queue.push((Reverse(dist), [i, j]));
                    }
                }
            }
        }
    }
    dists
        .into_iter()
        .filter(|&([i, j], _)| {
            [i, j] != start && (i == 0 || i == size - 1 || j == 0 || j == size - 1)
        })
        .collect()
}

fn solve_map(
    map: &[Vec<char>],
    tile_size: usize,
    tiles: &HashMap<char, HashMap<[usize; 2], Vec<([usize; 2], usize)>>>,
) -> HashMap<[usize; 2], Vec<([usize; 2], usize)>> {
    let size = map.len() * tile_size;
    let mut res = HashMap::new();
    for [i, j] in (0..map.len() - 1).flat_map(|x| {
        [
            [0, x],
            [x, map.len() - 1],
            [map.len() - 1 - x, 0],
            [map.len() - 1, map.len() - 1 - x],
        ]
    }) {
        for [si, sj] in tiles[&map[i][j]].keys() {
            let [i, j] = [i * tile_size + si, j * tile_size + sj];
            if i == 0 || i == size - 1 || j == 0 || j == size - 1 {
                let sol = solve_map_entry([i, j], map, tile_size, tiles);
                if !sol.is_empty() {
                    res.insert([i, j], sol);
                }
            }
        }
    }
    res
}

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut spl_maps = HashMap::<char, Vec<Vec<char>>>::new();
    let mut rec_maps = HashMap::<char, Vec<Vec<char>>>::new();
    for room in input.split("\n\n\n") {
        let (name, maps) = room.split_once("\n\n").unwrap();
        let (rec, spl) = maps.split_once("\n\n").unwrap();
        let name = name.as_bytes()[6] as char;
        rec_maps.insert(name, rec.lines().map(|l| l.chars().collect()).collect());
        spl_maps.insert(name, spl.lines().map(|l| l.chars().collect()).collect());
    }
    let mut size = 1;
    let mut sols = HashMap::from([
        ('#', HashMap::new()),
        ('.', HashMap::from([([0, 0], vec![([0, 0], 0)])])),
    ]);
    for maps in iter::once(&spl_maps).chain(iter::repeat_n(&rec_maps, 9)) {
        let mut new_sols = HashMap::new();
        for (id, room) in maps {
            new_sols.insert(*id, solve_map(room, size, &sols));
        }
        size *= maps.values().next().unwrap().len();
        sols = new_sols;
    }
    println!(
        "Result: {}",
        sols[&'T']
            .iter()
            .flat_map(|(s, m)| m.iter().map(move |(e, v)| (s, e, v)))
            .filter(|(s, e, _)| s[1] == 0 && e[1] == size - 1)
            .map(|(_, _, v)| v)
            .min()
            .unwrap()
    );
}
