use std::io::{Read, stdin};

const ORDER: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut pos = 0;
    for instr in input.chars() {
        if let Some(off) = ORDER.iter().position(|&i| i == instr) {
            pos += 6 - (6 + pos % 6 - off) % 6;
        }
    }
    println!("Result: {pos}");
}
