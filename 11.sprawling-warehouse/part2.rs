use std::io::stdin;

enum Cond {
    Always,
    IfLt(i64),
    IfGt(i64),
}

enum Inst {
    Add(i64),
    Sub(i64),
}

fn main() {
    let insts = stdin()
        .lines()
        .map(|line| {
            let line = line.unwrap();
            let (_, inst) = line.split_once(" = ").unwrap();
            let (op, cond) = inst.split_once(" if acc ").unwrap_or((inst, ""));
            (
                (if let Some(imm) = op.strip_prefix("acc + ") {
                    Inst::Add(imm.parse().unwrap())
                } else if let Some(imm) = op.strip_suffix(" - acc") {
                    Inst::Sub(imm.parse().unwrap())
                } else {
                    unreachable!()
                }),
                (if let Some(imm) = cond.strip_prefix("< ") {
                    Cond::IfLt(imm.parse().unwrap())
                } else if let Some(imm) = cond.strip_prefix("> ") {
                    Cond::IfGt(imm.parse().unwrap())
                } else {
                    Cond::Always
                }),
            )
        })
        .collect::<Vec<_>>();
    let mut accs = vec![[2026, 2026]];
    for (inst, cond) in insts.into_iter().rev() {
        let mut prev_accs = Vec::new();
        for [start, end] in accs {
            prev_accs.push(match cond {
                Cond::Always => [0, -1],
                Cond::IfLt(imm) => [start.max(imm), end],
                Cond::IfGt(imm) => [start, end.min(imm)],
            });
            let [start, end] = match inst {
                Inst::Add(imm) => [start - imm, end - imm],
                Inst::Sub(imm) => [imm - end, imm - start],
            };
            prev_accs.push(match cond {
                Cond::Always => [start, end],
                Cond::IfLt(imm) => [start, end.min(imm - 1)],
                Cond::IfGt(imm) => [start.max(imm + 1), end],
            });
        }
        accs = prev_accs;
        accs.sort_unstable();
        let mut j = 0;
        for i in 0..accs.len() {
            let [s, e] = accs[i];
            if s <= e {
                if j > 0 && s <= accs[j - 1][1] + 1 {
                    accs[j - 1][1] = e;
                } else {
                    accs[j] = [s, e];
                    j += 1;
                }
            }
        }
        accs.truncate(j);
    }
    let mut cnt = 0;
    for [start, end] in accs {
        cnt += end - start + 1;
    }
    println!("Result: {cnt}");
}
