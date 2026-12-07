mod common;

fn main() {
    let (ids, val) = common::parse_input();
    println!(
        "Result: {},{}",
        val[2 * ids["SHOVEL"]],
        val[2 * ids["SHOVEL"] + 1]
    );
}
