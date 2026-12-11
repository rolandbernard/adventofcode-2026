use std::io::stdin;

pub enum Cond {
    Always,
    IfLt(i64),
    IfGt(i64),
}

pub enum Inst {
    Add(i64),
    Sub(i64),
}

pub fn parse_input() -> Vec<(Inst, Cond)> {
    stdin()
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
        .collect::<Vec<_>>()
}
