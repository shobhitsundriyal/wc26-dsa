// E. Find K-th Node in Linked List
// https://codeforces.com/group/DNruwPkRNA/contest/739812/problem/E
//
// Input (template driver)
//   Line 1: n (0 <= n <= 1e5)
//   Next: n integers (node values)
//   Then: k (1 <= k <= 1e9, 1-indexed)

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
    let k: i64 = it.next().expect("missing k").parse().unwrap();

    let _ = (&a, k);

    // TODO: solve (findKth)
}
