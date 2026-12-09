use std::io::stdin;

const UP: [isize; 2] = [-1, 0];
const DOWN: [isize; 2] = [1, 0];
const LEFT: [isize; 2] = [0, -1];
const RIGHT: [isize; 2] = [0, 1];

pub fn parse_input() -> Vec<Vec<char>> {
    stdin()
        .lines()
        .map(|e| e.unwrap().chars().collect::<Vec<_>>())
        .collect::<Vec<_>>()
}

fn connect(map: &[Vec<char>], [i, j]: [usize; 2], [di, dj]: [isize; 2]) -> i8 {
    let [ni, nj] = [i.wrapping_add_signed(di), j.wrapping_add_signed(dj)];
    if ni < map.len() && nj < map[ni].len() {
        match ([di, dj], map[ni][nj]) {
            (LEFT, '#' | '|' | '7' | 'J')
            | (RIGHT, '#' | '|' | 'F' | 'L')
            | (UP, '#' | '-' | 'L' | 'J')
            | (DOWN, '#' | '-' | '7' | 'F') => -1,
            (LEFT, '-' | 'F' | 'L')
            | (RIGHT, '-' | '7' | 'J')
            | (UP, '|' | 'F' | '7')
            | (DOWN, '|' | 'L' | 'J') => 1,
            _ => 0,
        }
    } else {
        -1
    }
}

fn get_rep(merge: &mut [Vec<([usize; 2], usize)>], [i, j]: [usize; 2]) -> [usize; 2] {
    let [ni, nj] = merge[i][j].0;
    if i != ni || j != nj {
        merge[i][j].0 = get_rep(merge, [ni, nj]);
    }
    merge[i][j].0
}

fn simple_modify(
    map: &mut [Vec<char>],
    merge: &mut [Vec<([usize; 2], usize)>],
    size: usize,
    [i, j]: [usize; 2],
    val: char,
) -> bool {
    if map[i][j] == '.' && !"#.".contains(val) {
        map[i][j] = val;
        let [pos, neg] = match map[i][j] {
            '|' => [[UP, DOWN], [LEFT, RIGHT]],
            '-' => [[LEFT, RIGHT], [UP, DOWN]],
            'F' => [[RIGHT, DOWN], [LEFT, UP]],
            '7' => [[LEFT, DOWN], [RIGHT, UP]],
            'L' => [[RIGHT, UP], [LEFT, DOWN]],
            'J' => [[LEFT, UP], [RIGHT, DOWN]],
            _ => unreachable!(),
        };
        if pos.map(|d| connect(map, [i, j], d) >= 0) != [true, true] {
            return false;
        }
        if neg.map(|d| connect(map, [i, j], d) <= 0) != [true, true] {
            return false;
        }
        let [(c1, [ri1, rj1]), (c2, [ri2, rj2])] = pos.map(|[di, dj]| {
            let [ni, nj] = [i.wrapping_add_signed(di), j.wrapping_add_signed(dj)];
            (map[ni][nj], get_rep(merge, [ni, nj]))
        });
        if c1 != '.' && c2 != '.' && [ri1, rj1] == [ri2, rj2] && merge[ri1][rj1].1 != size - 1 {
            return false;
        }
        if c1 != '.' {
            merge[ri1][rj1].0 = [i, j];
            merge[i][j].1 += merge[ri1][rj1].1;
        }
        if c2 != '.' {
            merge[ri2][rj2].0 = [i, j];
            merge[i][j].1 += merge[ri2][rj2].1;
        }
        true
    } else {
        map[i][j] == val
    }
}

pub fn modify(
    map: &mut [Vec<char>],
    merge: &mut [Vec<([usize; 2], usize)>],
    size: usize,
    [i, j]: [usize; 2],
    val: char,
    queue: &mut Vec<[usize; 2]>,
) -> bool {
    map[i][j] == val || {
        if simple_modify(map, merge, size, [i, j], val) {
            for [di, dj] in [LEFT, RIGHT, UP, DOWN] {
                let [ni, nj] = [i.wrapping_add_signed(di), j.wrapping_add_signed(dj)];
                if ni < map.len() && nj < map[ni].len() && map[ni][nj] != '#' {
                    queue.push([ni, nj]);
                }
            }
            true
        } else {
            false
        }
    }
}

fn reduce_at(
    map: &mut [Vec<char>],
    merge: &mut [Vec<([usize; 2], usize)>],
    size: usize,
    [i, j]: [usize; 2],
    queue: &mut Vec<[usize; 2]>,
) -> bool {
    let [l, r, u, d] = [
        connect(map, [i, j], LEFT),
        connect(map, [i, j], RIGHT),
        connect(map, [i, j], UP),
        connect(map, [i, j], DOWN),
    ];
    if ([u, d] == [1, 1] || [l, r] == [-1, -1]) && !modify(map, merge, size, [i, j], '|', queue) {
        return false;
    }
    if ([l, r] == [1, 1] || [u, d] == [-1, -1]) && !modify(map, merge, size, [i, j], '-', queue) {
        return false;
    }
    if ([r, d] == [1, 1] || [l, u] == [-1, -1]) && !modify(map, merge, size, [i, j], 'F', queue) {
        return false;
    }
    if ([l, d] == [1, 1] || [r, u] == [-1, -1]) && !modify(map, merge, size, [i, j], '7', queue) {
        return false;
    }
    if ([r, u] == [1, 1] || [l, d] == [-1, -1]) && !modify(map, merge, size, [i, j], 'L', queue) {
        return false;
    }
    if ([l, u] == [1, 1] || [r, d] == [-1, -1]) && !modify(map, merge, size, [i, j], 'J', queue) {
        return false;
    }
    true
}

pub fn reduce(
    map: &mut [Vec<char>],
    merge: &mut [Vec<([usize; 2], usize)>],
    size: usize,
    queue: &mut Vec<[usize; 2]>,
) -> bool {
    while let Some(pos) = queue.pop() {
        if !reduce_at(map, merge, size, pos, queue) {
            return false;
        }
    }
    true
}

pub fn init_state(
    map: &mut Vec<Vec<char>>,
) -> (Vec<Vec<([usize; 2], usize)>>, usize, Vec<[usize; 2]>) {
    let omap = map.clone();
    let mut merge = vec![vec![([0, 0], 0); map[0].len()]; map.len()];
    let mut size = 0;
    let mut queue = Vec::new();
    for i in 0..map.len() {
        for j in 0..map[i].len() {
            merge[i][j].0 = [i, j];
            if omap[i][j] != '#' {
                map[i][j] = '.';
                size += 1;
                merge[i][j].1 = 1;
                queue.push([i, j]);
            }
        }
    }
    for i in 0..map.len() {
        for j in 0..map[i].len() {
            assert!(simple_modify(map, &mut merge, size, [i, j], omap[i][j]));
        }
    }
    (merge, size, queue)
}

pub fn count_cost(map: &[Vec<char>]) -> usize {
    let mut cost = 0;
    for (i, row) in map.iter().enumerate() {
        for (j, &c) in row.iter().enumerate() {
            cost += (1 + i + 1000 * j)
                * (match c {
                    '#' | '.' => 0,
                    '|' => 2,
                    '-' => 3,
                    'F' => 5,
                    '7' => 7,
                    'L' => 11,
                    'J' => 13,
                    _ => unreachable!(),
                });
        }
    }
    cost
}
