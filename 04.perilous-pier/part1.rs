use std::io::stdin;

fn main() {
    let mut cnt = 0;
    for line in stdin().lines().map(Result::unwrap) {
        for n in 1..=line.len() {
            let mut sol = vec!['?'; n];
            let mut ok = true;
            for (i, c) in line.chars().enumerate() {
                if c != '?' {
                    if sol[i % n] == '?' {
                        sol[i % n] = c;
                    } else if sol[i % n] != c {
                        ok = false;
                        break;
                    }
                }
            }
            if ok {
                cnt += n;
                break;
            }
        }
    }
    println!("Result: {cnt}");
}
