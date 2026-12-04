use std::io::stdin;

mod common;

fn main() {
    let cnt = stdin()
        .lines()
        .map(|e| common::solve_barcode(&e.unwrap()))
        .sum::<usize>();
    println!("Result: {cnt}");
}
