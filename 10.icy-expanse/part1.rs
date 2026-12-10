use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    io::{Read, stdin},
};

type State = Vec<[usize; 2]>;

fn is_solved(robot: &State, shelter: &State) -> bool {
    robot.iter().all(|&r| shelter.contains(&r))
}

fn is_valid(robot: &State, map: &[Vec<char>]) -> bool {
    robot.iter().enumerate().all(|(i, &r)| {
        map[r[0]][r[1]] != '#' && robot.iter().enumerate().all(|(j, &s)| i == j || r != s)
    })
}

fn insert_state(
    robot: &State,
    dist: usize,
    shelter: &State,
    dists: &mut HashMap<State, usize>,
    queue: &mut BinaryHeap<(Reverse<usize>, usize, State)>,
) {
    if let Some(entry) = dists.get_mut(robot) {
        if *entry <= dist {
            return;
        }
        *entry = dist;
    } else {
        dists.insert(robot.clone(), dist);
    }
    queue.push((
        Reverse(
            dist + robot
                .iter()
                .map(|&[ri, rj]| {
                    shelter
                        .iter()
                        .map(|&[si, sj]| ri.abs_diff(si) + rj.abs_diff(sj))
                        .min()
                        .unwrap()
                })
                .sum::<usize>(),
        ),
        dist,
        robot.clone(),
    ));
}

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut prod = 1;
    for board in input.split("\n\n") {
        let map = board
            .lines()
            .map(|e| e.chars().collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let mut robot = Vec::new();
        let mut shelter = Vec::new();
        for (i, row) in map.iter().enumerate() {
            for (j, c) in row.iter().enumerate() {
                if *c == '@' {
                    robot.push([i, j]);
                } else if *c == 'S' {
                    shelter.push([i, j]);
                }
            }
        }
        let mut dists = HashMap::new();
        let mut queue = BinaryHeap::new();
        insert_state(&robot, 0, &shelter, &mut dists, &mut queue);
        while let Some((Reverse(_), dist, mut robot)) = queue.pop() {
            if is_solved(&robot, &shelter) {
                println!("=> {dist}");
                prod *= dist;
                break;
            } else if dists[&robot] == dist {
                for r in 0..robot.len() {
                    let [i, j] = robot[r];
                    if !shelter.contains(&[i, j]) {
                        for [di, dj] in [[0, -1], [0, 1], [-1, 0], [1, 0]] {
                            robot[r] = [i.strict_add_signed(di), j.strict_add_signed(dj)];
                            if is_valid(&robot, &map) {
                                insert_state(&robot, dist + 1, &shelter, &mut dists, &mut queue);
                            }
                        }
                        robot[r] = [i, j];
                        break;
                    }
                }
            }
        }
    }
    println!("Result: {prod}");
}
