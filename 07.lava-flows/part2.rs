use std::{collections::HashMap, io::stdin};

pub fn solve_linear(m: &mut [Vec<f64>], b: &mut [f64], x: &mut [f64]) -> Option<bool> {
    let mut perm: Vec<usize> = (0..m.len()).collect();
    let mut pivot_col: Vec<usize> = vec![0; m.len()];
    let mut row = 0;
    for col in 0..x.len() {
        let p = (row..m.len())
            .max_by(|&r1, &r2| m[perm[r1]][col].abs().total_cmp(&m[perm[r2]][col].abs()))
            .unwrap();
        perm.swap(row, p);
        let pivot = m[perm[row]][col];
        if pivot != 0.0 {
            pivot_col[row] = col;
            for j in row + 1..m.len() {
                let mul = m[perm[j]][col] / pivot;
                for k in col..x.len() {
                    m[perm[j]][k] -= mul * m[perm[row]][k];
                }
                b[perm[j]] -= mul * b[perm[row]];
            }
            row += 1;
            if row == m.len() {
                break;
            }
        }
    }
    for r in row..m.len() {
        if b[perm[r]] != 0.0 {
            return None;
        }
    }
    for r in (0..row).rev() {
        let col = pivot_col[r];
        x[col] = b[perm[r]];
        for k in col + 1..x.len() {
            x[col] -= m[perm[r]][k] * x[k];
        }
        x[col] /= m[perm[r]][col];
    }
    Some(row == x.len())
}

fn main() {
    let lines = stdin().lines().map(Result::unwrap).collect::<Vec<_>>();
    let mut ids = HashMap::new();
    for line in &lines {
        let (out, inst) = line.split_once(" is ").unwrap();
        let (fst, rest) = inst.split_once(" ").unwrap();
        let next_id = ids.len();
        ids.entry(out.to_owned()).or_insert(next_id);
        if fst != "at" {
            if fst == "between" {
                let (a, b) = rest.split_once(" and ").unwrap();
                let next_id = ids.len();
                ids.entry(a.to_owned()).or_insert(next_id);
                let next_id = ids.len();
                ids.entry(b.to_owned()).or_insert(next_id);
            } else {
                let (_, a) = rest.split_once(" ").unwrap();
                let next_id = ids.len();
                ids.entry(a.to_owned()).or_insert(next_id);
            }
        }
    }
    let mut m = vec![vec![0.0; 2 * ids.len()]; 2 * lines.len()];
    let mut b = vec![0.0; 2 * lines.len()];
    for (i, line) in lines.iter().enumerate() {
        let (out, inst) = line.split_once(" is ").unwrap();
        let (fst, rest) = inst.split_once(" ").unwrap();
        m[2 * i][2 * ids[out]] = 1.0;
        m[2 * i + 1][2 * ids[out] + 1] = 1.0;
        if fst == "at" {
            let (x, y) = rest.split_once(",").unwrap();
            b[2 * i] = x.parse::<f64>().unwrap();
            b[2 * i + 1] = y.parse::<f64>().unwrap();
        } else if fst == "between" {
            let (a, b) = rest.split_once(" and ").unwrap();
            m[2 * i][2 * ids[a]] = -0.5;
            m[2 * i + 1][2 * ids[a] + 1] = -0.5;
            m[2 * i][2 * ids[b]] = -0.5;
            m[2 * i + 1][2 * ids[b] + 1] = -0.5;
        } else {
            let (x, y) = fst.split_once(",").unwrap();
            let (_, a) = rest.split_once(" ").unwrap();
            m[2 * i][2 * ids[a]] = -1.0;
            m[2 * i + 1][2 * ids[a] + 1] = -1.0;
            b[2 * i] = x.parse::<f64>().unwrap();
            b[2 * i + 1] = y.parse::<f64>().unwrap();
        }
    }
    let mut val = vec![0.0; 2 * ids.len()];
    solve_linear(&mut m.clone(), &mut b.clone(), &mut val).unwrap();
    println!("Result: {},{}", val[2 * ids["X"]], val[2 * ids["X"] + 1]);
}
