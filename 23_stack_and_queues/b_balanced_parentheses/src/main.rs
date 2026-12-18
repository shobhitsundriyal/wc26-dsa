// B. Balanced Parentheses
// https://codeforces.com/group/DNruwPkRNA/contest/741273/problem/B
//
// Input
//   Line 1: t (1 <= t <= 1e4)
//   Next t lines: one bracket string s each

use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut tokens: Vec<String> = Vec::new();
    for line in stdin.lock().lines() {
        tokens.extend(line.unwrap().split_whitespace().map(|t| t.to_string()));
    }

    let mut it = tokens.iter();
    let t: usize = it.next().expect("missing t").parse().unwrap();
    let strings: Vec<String> = (0..t)
        .map(|_| it.next().expect("missing string").clone())
        .collect();

    let _ = &strings;

    // TODO: solve
}
