use std::{collections::HashMap, io::stdin};

fn main() {
    let lines = stdin().lines().map(Result::unwrap).collect::<Vec<_>>();
    let mut pos = HashMap::new();
    let mut instr = Vec::new();
    for line in &lines {
        let (out, inst) = line.split_once(" is ").unwrap();
        let (fst, rest) = inst.split_once(" ").unwrap();
        if fst == "at" {
            let (x, y) = rest.split_once(",").unwrap();
            pos.insert(out, [x.parse::<i32>().unwrap(), y.parse().unwrap()]);
        } else if fst == "between" {
            let (a, b) = rest.split_once(" and ").unwrap();
            instr.push((out, 0, 0, a, b));
        } else {
            let (x, y) = fst.split_once(",").unwrap();
            let [x, y] = [x.parse::<i32>().unwrap(), y.parse().unwrap()];
            let (_, a) = rest.split_once(" ").unwrap();
            instr.push((out, x, y, a, ""));
        }
    }
    println!("{pos:?}");
    println!("{instr:?}");
    while !pos.contains_key("SHOVEL") {
        for &(id, dx, dy, a, b) in &instr {
            if let (Some([x, y]), "") = (pos.get(&a), b) {
                println!("{} {:?}", id, [x + dx, y + dy]);
                pos.insert(id, [x + dx, y + dy]);
            } else if let (Some([xa, ya]), Some([xb, yb])) = (pos.get(&a), pos.get(&b)) {
                println!("{} {:?}", id, [(xa + xb) / 2, (ya + yb) / 2]);
                pos.insert(id, [(xa + xb) / 2, (ya + yb) / 2]);
            }
        }
    }
    println!("{pos:?}");
    let [x, y] = pos["SHOVEL"];
    println!("Result: {x},{y}");
}
