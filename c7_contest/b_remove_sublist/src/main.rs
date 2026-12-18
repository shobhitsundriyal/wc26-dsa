// B. Remove Sublist
// https://codeforces.com/group/DNruwPkRNA/contest/740939/problem/B
//
// Input (template driver)
//   Line 1: t (number of test cases)
//   For each test case:
//     n l r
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
    let mut cases: Vec<(usize, usize, usize, Vec<i64>)> = Vec::with_capacity(t);

    for _ in 0..t {
        let n: usize = it.next().expect("missing n").parse().unwrap();
        let l: usize = it.next().expect("missing l").parse().unwrap();
        let r: usize = it.next().expect("missing r").parse().unwrap();
        let a: Vec<i64> = (0..n)
            .map(|_| it.next().expect("missing node value").parse().unwrap())
            .collect();
        cases.push((n, l, r, a));
    }

    let _ = &cases;

    // TODO: solve (removeSublist)
}
