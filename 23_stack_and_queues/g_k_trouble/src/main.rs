// G. K Trouble
// https://codeforces.com/group/DNruwPkRNA/contest/741273/problem/G
//
// Input
//   Line 1: s (lowercase English letters, 1 <= |s| <= 1e5)
//   Line 2: k (2 <= k <= 1e5)

use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut tokens: Vec<String> = Vec::new();
    for line in stdin.lock().lines() {
        tokens.extend(line.unwrap().split_whitespace().map(|t| t.to_string()));
    }

    let mut it = tokens.iter();
    let s = it.next().expect("missing string").clone();
    let k: usize = it.next().expect("missing k").parse().unwrap();

    let _ = (&s, k);

    // TODO: solve
}
