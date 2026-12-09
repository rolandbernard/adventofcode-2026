use std::io::stdin;

const UP: [isize; 2] = [-1, 0];
const DOWN: [isize; 2] = [1, 0];
const LEFT: [isize; 2] = [0, -1];
const RIGHT: [isize; 2] = [0, 1];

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

fn post_write_at(
    map: &mut [Vec<char>],
    merge: &mut [Vec<([usize; 2], usize)>],
    size: usize,
    [i, j]: [usize; 2],
) -> bool {
    let dirs = match map[i][j] {
        '|' => [UP, DOWN],
        '-' => [LEFT, RIGHT],
        'F' => [RIGHT, DOWN],
        '7' => [LEFT, DOWN],
        'L' => [RIGHT, UP],
        'J' => [LEFT, UP],
        _ => unreachable!(),
    };
    if dirs.map(|d| connect(map, [i, j], d) >= 0) != [true, true] {
        return false;
    }
    let [(c1, [ri1, rj1]), (c2, [ri2, rj2])] = dirs.map(|[di, dj]| {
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
}

fn modify(
    map: &mut [Vec<char>],
    merge: &mut [Vec<([usize; 2], usize)>],
    size: usize,
    [i, j]: [usize; 2],
    val: char,
    queue: &mut Vec<[usize; 2]>,
) -> bool {
    if map[i][j] == '.' {
        map[i][j] = val;
        if post_write_at(map, merge, size, [i, j]) {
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
    } else {
        map[i][j] == val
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

fn reduce(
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

fn solve_selecting(
    map: &mut Vec<Vec<char>>,
    merge: &mut Vec<Vec<([usize; 2], usize)>>,
    size: usize,
    pos: [usize; 2],
    queue: &mut Vec<[usize; 2]>,
) -> bool {
    for t in ['|', '-', 'F', '7', 'L', 'J'] {
        let (mut mapc, mut mergec) = (map.clone(), merge.clone());
        if modify(&mut mapc, &mut mergec, size, pos, t, queue)
            && reduce(&mut mapc, &mut mergec, size, queue)
            && solve_with(&mut mapc, &mut mergec, size, queue)
        {
            (*map, *merge) = (mapc, mergec);
            return true;
        }
    }
    false
}

fn solve_with(
    map: &mut Vec<Vec<char>>,
    merge: &mut Vec<Vec<([usize; 2], usize)>>,
    size: usize,
    queue: &mut Vec<[usize; 2]>,
) -> bool {
    for i in 0..map.len() {
        for j in 0..map[i].len() {
            if map[i][j] == '.' {
                return solve_selecting(map, merge, size, [i, j], queue);
            }
        }
    }
    true
}

fn solve(map: &mut Vec<Vec<char>>) -> bool {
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
            if !"#.".contains(omap[i][j]) {
                map[i][j] = omap[i][j];
                assert!(post_write_at(map, &mut merge, size, [i, j]));
            }
        }
    }
    if !reduce(map, &mut merge, size, &mut queue) {
        false
    } else {
        let ret = solve_with(map, &mut merge, size, &mut queue);
        for i in 0..map.len() {
            for j in 0..map[i].len() {
                if map[i][j] == '#' {
                    print!("{:7}", 999999);
                } else {
                    let [i, j] = get_rep(&mut merge, [i, j]);
                    print!("{:7}", (i * 1000 + j));
                }
            }
            println!();
        }
        ret
    }
}

fn main() {
    let mut map = stdin()
        .lines()
        .map(|e| e.unwrap().chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    println!("{}", solve(&mut map));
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
            print!("{c}");
        }
        println!();
    }
    for i in 0..map.len() {
        for j in 0..map[i].len() {
            if map[i][j] != '#' {
                let [pos, neg] = match map[i][j] {
                    '|' => [[UP, DOWN], [LEFT, RIGHT]],
                    '-' => [[LEFT, RIGHT], [UP, DOWN]],
                    'F' => [[RIGHT, DOWN], [LEFT, UP]],
                    '7' => [[LEFT, DOWN], [RIGHT, UP]],
                    'L' => [[RIGHT, UP], [LEFT, DOWN]],
                    'J' => [[LEFT, UP], [RIGHT, DOWN]],
                    _ => unreachable!(),
                };
                if pos.map(|d| connect(&map, [i, j], d) == 1) != [true, true] {
                    println!("err {i} {j}");
                }
                if neg.map(|d| connect(&map, [i, j], d) == -1) != [true, true] {
                    println!("err {i} {j}");
                }
            }
        }
    }
    println!("Result: {cost}");
}
// 8784322590
