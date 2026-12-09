use std::io::stdin;

fn can_connect(map: &[Vec<char>], i: usize, j: usize, di: isize, dj: isize) -> i8 {
    let [ni, nj] = [i.wrapping_add_signed(di), j.wrapping_add_signed(dj)];
    if ni < map.len() && nj < map[ni].len() {
        match (di, dj, map[ni][nj]) {
            (0, -1, '#' | '|' | '7' | 'J')
            | (0, 1, '#' | '|' | 'F' | 'L')
            | (-1, 0, '#' | '-' | 'L' | 'J')
            | (1, 0, '#' | '-' | '7' | 'F') => -1,
            (0, -1, '-' | 'F' | 'L')
            | (0, 1, '-' | '7' | 'J')
            | (-1, 0, '|' | 'F' | '7')
            | (1, 0, '|' | 'L' | 'J') => 1,
            _ => 0,
        }
    } else {
        -1
    }
}

fn main() {
    let mut map = stdin()
        .lines()
        .map(|e| e.unwrap().chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let mut queue = Vec::new();
    for i in 0..map.len() {
        for j in 0..map[i].len() {
            if map[i][j] == '.' {
                queue.push((i, j));
            }
        }
    }
    while let Some((i, j)) = queue.pop() {
        if map[i][j] == '.' {
            match [
                can_connect(&map, i, j, 0, -1),
                can_connect(&map, i, j, 0, 1),
                can_connect(&map, i, j, -1, 0),
                can_connect(&map, i, j, 1, 0),
            ] {
                [-1, -1, _, _] | [_, _, 1, 1] => map[i][j] = '|',
                [_, _, -1, -1] | [1, 1, _, _] => map[i][j] = '-',
                [-1, _, -1, _] | [_, 1, _, 1] => map[i][j] = 'F',
                [_, -1, -1, _] | [1, _, _, 1] => map[i][j] = '7',
                [-1, _, _, -1] | [_, 1, 1, _] => map[i][j] = 'L',
                [_, -1, _, -1] | [1, _, 1, _] => map[i][j] = 'J',
                _ => { /* Can't infer. */ }
            }
            if map[i][j] != '.' {
                for [di, dj] in [[0, -1], [0, 1], [-1, 0], [1, 0]] {
                    let [ni, nj] = [i.wrapping_add_signed(di), j.wrapping_add_signed(dj)];
                    if ni < map.len() && nj < map[ni].len() {
                        queue.push((ni, nj));
                    }
                }
            }
        }
    }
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
    println!("Result: {cost}");
}
