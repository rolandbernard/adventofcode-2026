use std::io::stdin;

mod common;

fn main() {
    let line = stdin().lines().map(Result::unwrap).collect::<String>();
    println!("Result: {}", common::solve_barcode(&line));
}
