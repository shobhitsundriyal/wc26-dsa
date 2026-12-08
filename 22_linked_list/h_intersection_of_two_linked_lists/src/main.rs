// H. Intersection of Two Linked Lists
// https://codeforces.com/group/DNruwPkRNA/contest/739812/problem/H
//
// Input (template driver)
//   Line 1: na nb common
//   Next: (na - common) integers for list A
//   Next: (nb - common) integers for list B
//   Next: common integers shared by both lists

use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut tokens: Vec<String> = Vec::new();
    for line in stdin.lock().lines() {
        tokens.extend(line.unwrap().split_whitespace().map(|t| t.to_string()));
    }

    let mut it = tokens.iter();
    let na: usize = it.next().expect("missing na").parse().unwrap();
    let nb: usize = it.next().expect("missing nb").parse().unwrap();
    let common: usize = it.next().expect("missing common").parse().unwrap();

    let a: Vec<i64> = (0..na - common)
        .map(|_| it.next().expect("missing A value").parse().unwrap())
        .collect();
    let b: Vec<i64> = (0..nb - common)
        .map(|_| it.next().expect("missing B value").parse().unwrap())
        .collect();
    let shared: Vec<i64> = (0..common)
        .map(|_| it.next().expect("missing shared value").parse().unwrap())
        .collect();

    let _ = (&a, &b, &shared);

    // TODO: solve (getIntersectionNode)
}
