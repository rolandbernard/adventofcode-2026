use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
    ops::{Deref, DerefMut},
};

#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct State {
    data: [[u8; 2]; 12],
    len: u8,
}

impl State {
    pub fn new() -> Self {
        State {
            data: [[0; 2]; 12],
            len: 0,
        }
    }

    pub fn push(&mut self, val: [u8; 2]) {
        self.data[self.len as usize] = val;
        self.len += 1;
    }
}

impl Deref for State {
    type Target = [[u8; 2]];

    fn deref(&self) -> &Self::Target {
        &self.data[..self.len as usize]
    }
}

impl DerefMut for State {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.data[..self.len as usize]
    }
}

pub fn is_solved(robot: &State, shelter: &[Vec<usize>]) -> bool {
    robot
        .iter()
        .all(|&[i, j]| shelter[i as usize][j as usize] == 0)
}

pub fn insert_state(
    robot: &State,
    dist: usize,
    shelter: &[Vec<usize>],
    dists: &mut HashMap<State, usize>,
    queue: &mut BinaryHeap<(Reverse<usize>, usize, State)>,
    sum: bool,
) {
    if let Some(entry) = dists.get_mut(robot) {
        if *entry <= dist {
            return;
        }
        *entry = dist;
    } else {
        dists.insert(robot.clone(), dist);
    }
    let robo_dist = robot.iter().map(|&[i, j]| shelter[i as usize][j as usize]);
    queue.push((
        Reverse(
            dist + (if sum {
                robo_dist.sum::<usize>()
            } else {
                robo_dist.max().unwrap()
            }),
        ),
        dist,
        robot.clone(),
    ));
}

pub fn parse_input(board: &str) -> (Vec<Vec<char>>, State, Vec<Vec<usize>>) {
    let map = board
        .lines()
        .map(|e| e.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let mut robot = State::new();
    let mut shelter = vec![vec![usize::MAX; map[0].len()]; map.len()];
    let mut queue = VecDeque::new();
    for (i, row) in map.iter().enumerate() {
        for (j, c) in row.iter().enumerate() {
            if *c == '@' {
                robot.push([i as u8, j as u8]);
            } else if *c == 'S' {
                shelter[i][j] = 0;
                queue.push_back([i, j]);
            }
        }
    }
    while let Some([i, j]) = queue.pop_front() {
        for [di, dj] in [[0, -1], [0, 1], [-1, 0], [1, 0]] {
            let [ni, nj] = [i.strict_add_signed(di), j.strict_add_signed(dj)];
            if map[ni][nj] != '#' && shelter[i][j] + 1 < shelter[ni][nj] {
                shelter[ni][nj] = shelter[i][j] + 1;
                queue.push_back([ni, nj]);
            }
        }
    }
    (map, robot, shelter)
}
