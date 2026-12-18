// D. Kth Node From the Middle
// https://codeforces.com/group/DNruwPkRNA/contest/740939/problem/D
//
// Input (template driver)
//   Line 1: t (number of test cases)
//   For each test case:
//     n k
//     n integers (node values)

use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut tokens: Vec<String> = Vec::new();
    for line in stdin.lock().lines() {
        tokens.extend(line.unwrap().split_whitespace().map(|t| t.to_string()));
    }

    let mut it = tokens.iter();
    let t: usize = it.next().expect("missing t").parse().unwrap();
    let mut cases: Vec<(usize, i64, Vec<i64>)> = Vec::with_capacity(t);

    for _ in 0..t {
        let n: usize = it.next().expect("missing n").parse().unwrap();
        let k: i64 = it.next().expect("missing k").parse().unwrap();
        let a: Vec<i64> = (0..n)
            .map(|_| it.next().expect("missing node value").parse().unwrap())
            .collect();
        cases.push((n, k, a));
    }

    let _ = &cases;

    // TODO: solve (kthFromMiddle)
}
