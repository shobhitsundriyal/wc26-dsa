// E. Min Stack
// https://codeforces.com/group/DNruwPkRNA/contest/741273/problem/E
//
// Input (template driver)
//   Line 1: q
//   Next q operations: type int
//     1 x -> push(x)
//     2   -> pop()
//     3   -> top()
//     4   -> getMin()

use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut tokens: Vec<String> = Vec::new();
    for line in stdin.lock().lines() {
        tokens.extend(line.unwrap().split_whitespace().map(|t| t.to_string()));
    }

    let mut it = tokens.iter();
    let q: usize = it.next().expect("missing q").parse().unwrap();
    let mut ops: Vec<(u8, Option<i64>)> = Vec::with_capacity(q);

    for _ in 0..q {
        let kind: u8 = it.next().expect("missing operation type").parse().unwrap();
        let arg = if kind == 1 {
            Some(it.next().expect("missing push value").parse().unwrap())
        } else {
            None
        };
        ops.push((kind, arg));
    }

    let _ = &ops;

    // TODO: solve (MinStack)
}
