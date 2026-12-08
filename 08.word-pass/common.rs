use std::io::stdin;

fn map_to_seed(idx: usize, s_len: usize) -> usize {
    if idx <= s_len {
        idx
    } else {
        let mut h = (8 * (idx - s_len) + 1).isqrt() / 2;
        let mut v = s_len + h * (h + 1) / 2;
        while v < idx {
            h += 1;
            v = s_len + h * (h + 1) / 2;
        }
        map_to_seed(h + (v - idx), s_len)
    }
}

pub fn generate_word(start: usize, len: usize, seed: &str) -> String {
    let mut result = String::new();
    for i in 0..len {
        result.push(
            seed.chars()
                .nth(map_to_seed(start + i, seed.len()) - 1)
                .unwrap(),
        );
    }
    result
}

pub fn parse_input() -> (String, usize, usize) {
    let lines = stdin().lines().map(Result::unwrap).collect::<Vec<_>>();
    let seed = lines[0].split_once(": ").unwrap().1.to_owned();
    let start = lines[1].split_once(": ").unwrap().1.parse().unwrap();
    let length = lines[2].split_once(": ").unwrap().1.parse().unwrap();
    (seed, start, length)
}
