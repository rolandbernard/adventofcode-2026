use std::{collections::HashMap, ops::AddAssign};

fn main() {
    let mut cnt = HashMap::new();
    for id in std::io::stdin()
        .lines()
        .map(|e| e.unwrap().parse::<i64>().unwrap())
    {
        cnt.entry(id).or_insert(0).add_assign(1);
    }
    let mut cnt = cnt.into_iter().collect::<Vec<_>>();
    cnt.sort_by_key(|(_, c)| -c);
    let cnt = cnt.into_iter().take(3).map(|(id, _)| id).product::<i64>();
    println!("Result: {cnt}");
}
