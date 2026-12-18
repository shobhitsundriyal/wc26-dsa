// D. Maximum Nesting Depth
// https://codeforces.com/group/DNruwPkRNA/contest/741273/problem/D
//
// Input
//   Line 1: s (lowercase letters and balanced parentheses, 1 <= |s| <= 2e5)

use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut tokens: Vec<String> = Vec::new();
    for line in stdin.lock().lines() {
        tokens.extend(line.unwrap().split_whitespace().map(|t| t.to_string()));
    }

    let mut it = tokens.iter();
    let s = it.next().expect("missing string").clone();

    let _ = &s;

    // TODO: solve
}
