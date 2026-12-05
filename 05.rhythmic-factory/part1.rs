use std::collections::HashSet;

mod common;

fn explore(num: u64, depth: usize, btns: &[common::Button], seen: &mut HashSet<u64>) {
    seen.insert(num);
    if depth != 0 {
        for &btn in btns {
            explore(common::apply_button(num, btn), depth - 1, btns, seen);
        }
    }
}

fn main() {
    let btns = common::parse_buttons();
    let mut seen = HashSet::new();
    explore(0, 3, &btns, &mut seen);
    println!("Result: {}", seen.into_iter().sum::<u64>());
}
