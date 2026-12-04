fn solvable(line: &str, n: usize) -> bool {
    let mut sol = vec!['?'; n];
    for (i, c) in line.chars().enumerate() {
        if c != '?' {
            if sol[i % n] == '?' {
                sol[i % n] = c;
            } else if sol[i % n] != c {
                return false;
            }
        }
    }
    true
}

pub fn solve_barcode(line: &str) -> usize {
    for n in 1..line.len() {
        if solvable(line, n) {
            return n;
        }
    }
    line.len()
}
