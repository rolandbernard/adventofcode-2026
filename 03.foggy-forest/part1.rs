use std::io::stdin;

fn main() {
    let map = stdin()
        .lines()
        .map(|l| l.unwrap().chars().map(|c| c == '#').collect())
        .collect::<Vec<Vec<_>>>();
    let mut cnt = 0;
    for i in 0..map.len() - 1 {
        for j in 0..map[i].len() - 1 {
            if map[i][j] {
                for k in 1..(map.len() - i).min(map[i].len() - j) {
                    if map[i + k][j] && map[i][j + k] && map[i + k][j + k] {
                        cnt += 1;
                    }
                }
            }
        }
    }
    println!("Result: {cnt}");
}
