// S. Implement Queue using Linked List
// https://codeforces.com/group/DNruwPkRNA/contest/741273/problem/S
//
// Input (template driver)
//   Line 1: q
//   Next q operations: "push x", "pop", "front", "back", "empty", or "size"

use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut tokens: Vec<String> = Vec::new();
    for line in stdin.lock().lines() {
        tokens.extend(line.unwrap().split_whitespace().map(|t| t.to_string()));
    }

    let mut it = tokens.iter();
    let q: usize = it.next().expect("missing q").parse().unwrap();
    let mut ops: Vec<(String, Option<i64>)> = Vec::with_capacity(q);

    for _ in 0..q {
        let op = it.next().expect("missing operation").clone();
        let arg = if op == "push" {
            Some(it.next().expect("missing push value").parse().unwrap())
        } else {
            None
        };
        ops.push((op, arg));
    }

    let _ = &ops;

    // TODO: solve (MyQueue)
}
