use std::io::stdin;

pub fn parse_input() -> (usize, usize, Vec<Vec<bool>>) {
    let map = stdin()
        .lines()
        .map(|l| l.unwrap().chars().map(|c| c == '#').collect())
        .collect::<Vec<Vec<_>>>();
    (map.len(), map[0].len(), map)
}

pub fn solve_for(max_tilt: usize) -> usize {
    let (h, w, map) = parse_input();
    let mut cnt = 0;
    for i in 0..h - 1 {
        for j in 0..w - 1 {
            if map[i][j] {
                for k in 1..(h - i).min(w - j) {
                    for p in 0..(h - i - k).min(j + 1).min(max_tilt.saturating_add(1)) {
                        if map[i + p][j + k] && map[i + k][j - p] && map[i + k + p][j + k - p] {
                            cnt += 1;
                        }
                    }
                }
            }
        }
    }
    cnt
}
