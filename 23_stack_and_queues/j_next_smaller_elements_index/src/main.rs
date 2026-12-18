// J. Next Smaller Element's Index
// https://codeforces.com/group/DNruwPkRNA/contest/741273/problem/J
//
// Input
//   Line 1: n (1 <= n <= 2e5)
//   Line 2: n integers a1 .. an (1 <= ai <= 1e9)

use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut tokens: Vec<String> = Vec::new();
    for line in stdin.lock().lines() {
        tokens.extend(line.unwrap().split_whitespace().map(|t| t.to_string()));
    }

    let mut it = tokens.iter();
    let n: usize = it.next().expect("missing n").parse().unwrap();
    let a: Vec<u64> = (0..n)
        .map(|_| it.next().expect("missing array value").parse().unwrap())
        .collect();

    let _ = &a;

    // TODO: solve
}
