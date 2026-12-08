use std::io::stdin;

fn map_to_seed(idx: usize, s_len: usize) -> usize {
    if idx <= s_len {
        idx
    } else {
        let [mut l, mut h] = [1, idx];
        while l < h {
            let m = (l + h) / 2;
            let v = s_len + m * (m + 1) / 2;
            if idx <= v {
                h = m;
            } else {
                l = m + 1;
            }
        }
        let v = s_len + h * (h + 1) / 2;
        map_to_seed(h + (v - idx), s_len)
    }
}

fn main() {
    let lines = stdin().lines().map(Result::unwrap).collect::<Vec<_>>();
    let seed = lines[0].split_once(": ").unwrap().1;
    let start = (lines[1].split_once(": ").unwrap().1)
        .parse::<usize>()
        .unwrap();
    let length = (lines[2].split_once(": ").unwrap().1)
        .parse::<usize>()
        .unwrap();
    let mut result = String::new();
    for i in 0..length {
        result.push(
            seed.chars()
                .nth(map_to_seed(100000000000000 + start + i, seed.len()) - 1)
                .unwrap(),
        );
    }
    println!("Result: {result}");
}
