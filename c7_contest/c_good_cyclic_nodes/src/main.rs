// C. Good Cyclic Nodes
// https://codeforces.com/group/DNruwPkRNA/contest/740939/problem/C
//
// Input (template driver)
//   Line 1: t (number of test cases)
//   For each test case:
//     n k h
//     n integers (values of nodes 1..n)
//     n integers (next-node indices for nodes 1..n, 0 means null)

use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut tokens: Vec<String> = Vec::new();
    for line in stdin.lock().lines() {
        tokens.extend(line.unwrap().split_whitespace().map(|t| t.to_string()));
    }

    let mut it = tokens.iter();
    let t: usize = it.next().expect("missing t").parse().unwrap();
    let mut cases: Vec<(usize, i64, usize, Vec<i64>, Vec<usize>)> = Vec::with_capacity(t);

    for _ in 0..t {
        let n: usize = it.next().expect("missing n").parse().unwrap();
        let k: i64 = it.next().expect("missing k").parse().unwrap();
        let h: usize = it.next().expect("missing h").parse().unwrap();
        let values: Vec<i64> = (0..n)
            .map(|_| it.next().expect("missing node value").parse().unwrap())
            .collect();
        let next: Vec<usize> = (0..n)
            .map(|_| it.next().expect("missing next index").parse().unwrap())
            .collect();
        cases.push((n, k, h, values, next));
    }

    let _ = &cases;

    // TODO: solve (countGoodNodes)
}
