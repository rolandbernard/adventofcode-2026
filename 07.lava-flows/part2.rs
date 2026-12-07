mod common;

fn main() {
    let (ids, val) = common::parse_input();
    println!("Result: {},{}", val[2 * ids["X"]], val[2 * ids["X"] + 1]);
}
