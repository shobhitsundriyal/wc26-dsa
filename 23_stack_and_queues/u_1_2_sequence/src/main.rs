// U. 1 2 Sequence
// https://codeforces.com/group/DNruwPkRNA/contest/741273/problem/U
//
// Input
//   Line 1: n (1 <= n <= 1e5)

use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut tokens: Vec<String> = Vec::new();
    for line in stdin.lock().lines() {
        tokens.extend(line.unwrap().split_whitespace().map(|t| t.to_string()));
    }

    let mut it = tokens.iter();
    let n: usize = it.next().expect("missing n").parse().unwrap();

    let _ = n;

    // TODO: solve
}
