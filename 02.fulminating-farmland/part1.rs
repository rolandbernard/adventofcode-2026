use std::io::{Read, stdin};

fn main() {
    const ORDER: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut pos = 0;
    for instr in input.chars() {
        if let Some(off) = ORDER.iter().position(|&i| i == instr) {
            pos += 1;
            while pos % 6 != off {
                pos += 1;
            }
        }
    }
    println!("Result: {}", pos);
}
