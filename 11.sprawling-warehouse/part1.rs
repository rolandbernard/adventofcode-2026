use crate::common::{Cond, Inst};

mod common;

fn main() {
    let insts = common::parse_input();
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
