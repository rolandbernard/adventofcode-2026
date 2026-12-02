use std::io::{Read, stdin};

const ORDER: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut avail = [0; 6];
    for instr in input.chars() {
        if let Some(off) = ORDER.iter().position(|&i| i == instr) {
            avail[off] += 1;
        }
    }
    let mut pos = 0;
    while let Some((i, idx)) = (0..6)
        .map(|i| (i, ((pos % 6) + 6 - i) % 6))
        .find(|&(_, idx)| avail[idx] != 0)
    {
        avail[idx] -= 1;
        pos += 6 - i;
    }
    println!("Result: {pos}");
}
