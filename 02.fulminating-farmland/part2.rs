use std::io::{Read, stdin};

fn main() {
    const ORDER: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut avail = [0; 6];
    for instr in input.chars() {
        if let Some(off) = ORDER.iter().position(|&i| i == instr) {
            avail[off] += 1;
        }
    }
    let mut pos = 0;
    'outer: loop {
        for i in 0..6 {
            let idx = ((pos % 6) + 6 - i) % 6;
            if avail[idx] != 0 {
                avail[idx] -= 1;
                pos += 6 - i;
                continue 'outer;
            }
        }
        break;
    }
    println!("Result: {}", pos);
}
