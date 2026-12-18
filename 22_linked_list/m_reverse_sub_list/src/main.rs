// M. Reverse Sub-List
// https://codeforces.com/group/DNruwPkRNA/contest/739812/problem/M
//
// Input (template driver)
//   Line 1: n
//   Next: n integers (node values)
//   Then: left right (1-indexed, inclusive)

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
    let left: usize = it.next().expect("missing left").parse().unwrap();
    let right: usize = it.next().expect("missing right").parse().unwrap();

    let _ = (&a, left, right);

    // TODO: solve (reverseBetween)
}
