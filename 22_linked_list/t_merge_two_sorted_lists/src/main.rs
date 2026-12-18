// T. Merge Two Sorted Lists
// https://codeforces.com/group/DNruwPkRNA/contest/739812/problem/T
//
// Input (template driver)
//   Line 1: n1
//   Next: n1 integers (list A, sorted non-decreasing)
//   Then: n2
//   Next: n2 integers (list B, sorted non-decreasing)

use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut tokens: Vec<String> = Vec::new();
    for line in stdin.lock().lines() {
        tokens.extend(line.unwrap().split_whitespace().map(|t| t.to_string()));
    }

    let mut it = tokens.iter();
    let n1: usize = it.next().expect("missing n1").parse().unwrap();
    let a: Vec<i64> = (0..n1)
        .map(|_| it.next().expect("missing A value").parse().unwrap())
        .collect();

    let n2: usize = it.next().expect("missing n2").parse().unwrap();
    let b: Vec<i64> = (0..n2)
        .map(|_| it.next().expect("missing B value").parse().unwrap())
        .collect();

    let _ = (&a, &b);

    // TODO: solve (mergeTwoLists)
}
