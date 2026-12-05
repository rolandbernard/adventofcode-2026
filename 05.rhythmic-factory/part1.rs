use std::{collections::HashSet, io::stdin};

#[derive(Clone, Copy, Debug)]
enum Button {
    Cat(u64),
    Mul(u64),
    Div(u64),
    Rep(u64, u64),
    Oct,
    Bksp,
}

fn parse_button(text: &str) -> Button {
    match text {
        "[oct]" => Button::Oct,
        "[bksp]" => Button::Bksp,
        _ => {
            if text.starts_with("[*") {
                Button::Mul(text[2..text.len() - 1].parse().unwrap())
            } else if text.starts_with("[/") {
                Button::Div(text[2..text.len() - 1].parse().unwrap())
            } else if let Some(idx) = text.find("->") {
                Button::Rep(
                    text[1..idx].parse().unwrap(),
                    text[idx + 2..text.len() - 1].parse().unwrap(),
                )
            } else {
                Button::Cat(text[1..text.len() - 1].parse().unwrap())
            }
        }
    }
}

fn apply_button(mut num: u64, btn: Button) -> u64 {
    match btn {
        Button::Cat(val) => 10 * num + val,
        Button::Mul(val) => num * val,
        Button::Div(val) => num / val,
        Button::Rep(org, new) => {
            let mut res = 0;
            let mut mul = 1;
            while num != 0 || mul == 1 {
                if (num % 10) == org {
                    res += mul * new;
                } else {
                    res += mul * (num % 10);
                }
                num /= 10;
                mul *= 10;
            }
            res
        }
        Button::Oct => {
            let mut res = 0;
            let mut mul = 1;
            while num != 0 || mul == 1 {
                res += mul * (num % 8);
                num /= 8;
                mul *= 10;
            }
            res
        }
        Button::Bksp => num / 10,
    }
}

fn explore(num: u64, depth: usize, btns: &[Button], seen: &mut HashSet<u64>) {
    seen.insert(num);
    if depth != 0 {
        for &btn in btns {
            explore(apply_button(num, btn), depth - 1, btns, seen);
        }
    }
}

fn main() {
    let btns = stdin()
        .lines()
        .flat_map(|e| {
            e.unwrap()
                .split_whitespace()
                .map(parse_button)
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let mut seen = HashSet::new();
    explore(0, 3, &btns, &mut seen);
    println!("Result: {}", seen.into_iter().sum::<u64>());
}
