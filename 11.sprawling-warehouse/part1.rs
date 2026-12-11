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
    let mut acc = 2026;
    for (inst, cond) in insts {
        if match cond {
            Cond::Always => true,
            Cond::IfLt(imm) => acc < imm,
            Cond::IfGt(imm) => acc > imm,
        } {
            acc = match inst {
                Inst::Add(imm) => acc + imm,
                Inst::Sub(imm) => imm - acc,
            }
        }
    }
    println!("Result: {acc}");
}
