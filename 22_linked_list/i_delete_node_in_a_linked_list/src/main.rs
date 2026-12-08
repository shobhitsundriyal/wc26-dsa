// I. Delete Node in a Linked List
// https://codeforces.com/group/DNruwPkRNA/contest/739812/problem/I
//
// Input (template driver)
//   Line 1: n (1 <= n <= 1e5)
//   Next: n integers (node values)
//   Then: pos (0-indexed position of the node to delete)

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
    let pos: usize = it.next().expect("missing pos").parse().unwrap();

    let _ = (&a, pos);

    // TODO: solve (deleteNode)
}
