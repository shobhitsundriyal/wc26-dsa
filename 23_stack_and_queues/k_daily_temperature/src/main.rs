// K. Daily Temperature
// https://codeforces.com/group/DNruwPkRNA/contest/741273/problem/K
//
// Input
//   Line 1: n (1 <= n <= 1e5)
//   Line 2: n integers t1 .. tn (1 <= ti <= 1e9)

use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut tokens: Vec<String> = Vec::new();
    for line in stdin.lock().lines() {
        tokens.extend(line.unwrap().split_whitespace().map(|t| t.to_string()));
    }

    let mut it = tokens.iter();
    let n: usize = it.next().expect("missing n").parse().unwrap();
    let t: Vec<u64> = (0..n)
        .map(|_| it.next().expect("missing temperature").parse().unwrap())
        .collect();

    let _ = &t;

    // TODO: solve
}
