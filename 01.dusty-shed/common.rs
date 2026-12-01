use std::{collections::HashMap, io::stdin, ops::AddAssign};

pub fn solve_for_order(reverse: bool) -> i64 {
    let mut cnt = HashMap::new();
    for id in stdin().lines().map(|e| e.unwrap().parse::<i64>().unwrap()) {
        cnt.entry(id).or_insert(0).add_assign(1);
    }
    let mut cnt = cnt.into_iter().collect::<Vec<_>>();
    cnt.sort_by_key(|&(_, c)| if reverse { -c } else { c });
    cnt.into_iter().take(3).map(|(id, _)| id).product::<i64>()
}
