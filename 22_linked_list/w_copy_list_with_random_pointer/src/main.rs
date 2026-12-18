// W. Copy List with Random Pointer
// https://codeforces.com/group/DNruwPkRNA/contest/739812/problem/W
//
// Input (template driver)
//   Line 1: n
//   Next: n integers (node values)
//   Then: n integers (random-pointer indices, -1 means null)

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
    let random: Vec<i64> = (0..n)
        .map(|_| it.next().expect("missing random index").parse().unwrap())
        .collect();

    let _ = (&a, &random);

    // TODO: solve (copyRandomList)
}
