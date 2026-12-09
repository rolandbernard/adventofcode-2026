mod common;

fn solve_selecting(
    map: &mut Vec<Vec<char>>,
    merge: &mut Vec<Vec<([usize; 2], usize)>>,
    size: usize,
    pos: [usize; 2],
    queue: &mut Vec<[usize; 2]>,
) -> bool {
    for t in ['|', '-', 'F', '7', 'L', 'J'] {
        let (mut mapc, mut mergec) = (map.clone(), merge.clone());
        if common::modify(&mut mapc, &mut mergec, size, pos, t, queue)
            && common::reduce(&mut mapc, &mut mergec, size, queue)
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
    let (mut merge, size, mut queue) = common::init_state(map);
    if !common::reduce(map, &mut merge, size, &mut queue) {
        false
    } else {
        solve_with(map, &mut merge, size, &mut queue)
    }
}

fn main() {
    let mut map = common::parse_input();
    assert!(solve(&mut map));
    println!("Result: {}", common::count_cost(&map));
}
