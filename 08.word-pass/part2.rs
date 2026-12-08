mod common;

fn main() {
    let (seed, start, len) = common::parse_input();
    println!(
        "Result: {}",
        common::generate_word(100000000000000 + start, len, &seed)
    );
}
