// P. Starting Point in a Cycle
// https://codeforces.com/group/DNruwPkRNA/contest/739812/problem/P
//
// Input (template driver)
//   Line 1: n
//   Next: n integers (node values)
//   Then: pos (-1 if there is no cycle, otherwise the 0-indexed tail target)

use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut tokens: Vec<String> = Vec::new();
    for line in stdin.lock().lines() {
        tokens.extend(line.unwrap().split_whitespace().map(|t| t.to_string()));
    }

    let mut it = tokens.iter();
    let n: usize = it.next().expect("missing n").parse().unwrap();
    let a: Vec<i64> = (0..n)
        .map(|_| it.next().expect("missing node value").parse().unwrap())
        .collect();
    let pos: i64 = it.next().expect("missing pos").parse().unwrap();

    let _ = (&a, pos);

    // TODO: solve (detectCycle)
}
