use std::collections::HashSet;

mod common;

fn explore(num: u64, btns: &[common::Button], seen: &mut HashSet<u64>) {
    if num < 10000 && seen.insert(num) {
        for &btn in btns {
            explore(common::apply_button(num, btn), btns, seen);
        }
    }
}

fn main() {
    let btns = common::parse_buttons();
    let mut seen = HashSet::new();
    explore(0, &btns, &mut seen);
    println!("Result: {}", seen.into_iter().sum::<u64>());
}
