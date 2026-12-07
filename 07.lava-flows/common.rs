use std::{collections::HashMap, io::stdin};

fn solve_linear(m: &mut [HashMap<usize, f64>], b: &mut [f64], x: &mut [f64]) -> Option<bool> {
    let mut perm: Vec<usize> = (0..m.len()).collect();
    let mut pivot_col: Vec<usize> = vec![0; m.len()];
    let mut row = 0;
    for col in 0..x.len() {
        if row == m.len() {
            break;
        }
        let p = (row..m.len())
            .max_by(|&r1, &r2| {
                (m[perm[r1]].get(&col).unwrap_or(&0.0).abs())
                    .total_cmp(&m[perm[r2]].get(&col).unwrap_or(&0.0).abs())
            })
            .unwrap();
        perm.swap(row, p);
        if let Some(&pivot) = m[perm[row]].get(&col)
            && pivot != 0.0
        {
            pivot_col[row] = col;
            for j in row + 1..m.len() {
                if let Some(head) = m[perm[j]].remove(&col)
                    && head != 0.0
                {
                    let mul = head / pivot;
                    let [piv, sub] = m.get_disjoint_mut([perm[row], perm[j]]).unwrap();
                    for (&k, &v) in piv.iter().filter(|&(&k, _)| k > col) {
                        *sub.entry(k).or_insert(0.0) -= mul * v;
                    }
                    b[perm[j]] -= mul * b[perm[row]];
                }
            }
            row += 1;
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
        for (&k, &v) in m[perm[r]].iter().filter(|&(&k, _)| k > col) {
            x[col] -= v * x[k];
        }
        x[col] /= m[perm[r]][&col];
    }
    Some(row == x.len())
}

pub fn parse_input() -> (HashMap<String, usize>, Vec<f64>) {
    let lines = stdin().lines().map(Result::unwrap).collect::<Vec<_>>();
    let mut ids = HashMap::new();
    let mut id = |name: &str| {
        let next_id = ids.len();
        *ids.entry(name.to_owned()).or_insert(next_id)
    };
    let mut m = vec![HashMap::new(); 2 * lines.len()];
    let mut b = vec![0.0; 2 * lines.len()];
    for (i, line) in lines.iter().enumerate() {
        let (out, inst) = line.split_once(" is ").unwrap();
        let (fst, rest) = inst.split_once(" ").unwrap();
        m[2 * i].insert(2 * id(out), 1.0);
        m[2 * i + 1].insert(2 * id(out) + 1, 1.0);
        if fst == "at" {
            let (x, y) = rest.split_once(",").unwrap();
            b[2 * i] = x.parse::<f64>().unwrap();
            b[2 * i + 1] = y.parse::<f64>().unwrap();
        } else if fst == "between" {
            let (a, b) = rest.split_once(" and ").unwrap();
            m[2 * i].insert(2 * id(a), -0.5);
            m[2 * i + 1].insert(2 * id(a) + 1, -0.5);
            m[2 * i].insert(2 * id(b), -0.5);
            m[2 * i + 1].insert(2 * id(b) + 1, -0.5);
        } else {
            let (x, y) = fst.split_once(",").unwrap();
            let (_, a) = rest.split_once(" ").unwrap();
            m[2 * i].insert(2 * id(a), -1.0);
            m[2 * i + 1].insert(2 * id(a) + 1, -1.0);
            b[2 * i] = x.parse::<f64>().unwrap();
            b[2 * i + 1] = y.parse::<f64>().unwrap();
        }
    }
    let mut val = vec![0.0; 2 * ids.len()];
    solve_linear(&mut m.clone(), &mut b.clone(), &mut val).unwrap();
    (ids, val)
}
