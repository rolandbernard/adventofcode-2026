mod common;

fn main() {
    let mut map = common::parse_input();
    let (mut merge, size, mut queue) = common::init_state(&mut map);
    assert!(common::reduce(&mut map, &mut merge, size, &mut queue));
    println!("Result: {}", common::count_cost(&map));
}
