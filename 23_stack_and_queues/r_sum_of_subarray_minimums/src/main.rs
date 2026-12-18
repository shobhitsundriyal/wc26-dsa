// R. Sum of Subarray Minimums
// https://codeforces.com/group/DNruwPkRNA/contest/741273/problem/R
//
// Input
//   Line 1: t (1 <= t <= 1e4)
//   For each test case:
//     n (1 <= n <= 2e5)
//     n integers a1 .. an (1 <= ai <= 1e6)
//   Sum of n over all test cases <= 2e5.

use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut tokens: Vec<String> = Vec::new();
    for line in stdin.lock().lines() {
        tokens.extend(line.unwrap().split_whitespace().map(|t| t.to_string()));
    }

    let mut it = tokens.iter();
    let t: usize = it.next().expect("missing t").parse().unwrap();
    let mut cases: Vec<(usize, Vec<u64>)> = Vec::with_capacity(t);

    for _ in 0..t {
        let n: usize = it.next().expect("missing n").parse().unwrap();
        let a: Vec<u64> = (0..n)
            .map(|_| it.next().expect("missing array value").parse().unwrap())
            .collect();
        cases.push((n, a));
    }

    let _ = &cases;

    // TODO: solve
}
