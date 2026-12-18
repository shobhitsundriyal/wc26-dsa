// V. Valid Numbers
// https://codeforces.com/group/DNruwPkRNA/contest/741273/problem/V
//
// Input
//   Line 1: 10 integers b0 .. b9 (each 0 or 1; 1 = digit allowed)
//   Line 2: n (1 <= n <= 1e4)

use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut tokens: Vec<String> = Vec::new();
    for line in stdin.lock().lines() {
        tokens.extend(line.unwrap().split_whitespace().map(|t| t.to_string()));
    }

    let mut it = tokens.iter();
    let allowed: Vec<u8> = (0..10)
        .map(|_| it.next().expect("missing digit flag").parse().unwrap())
        .collect();
    let n: usize = it.next().expect("missing n").parse().unwrap();

    let _ = (&allowed, n);

    // TODO: solve
}
