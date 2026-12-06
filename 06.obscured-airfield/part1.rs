mod common;

fn main() {
    let map = common::parse_input();
    let len = map.len();
    println!("Result: {}", map[len / 2][len / 2]);
}
