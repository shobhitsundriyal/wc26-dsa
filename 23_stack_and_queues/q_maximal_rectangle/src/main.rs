// Q. Maximal Rectangle
// https://codeforces.com/group/DNruwPkRNA/contest/741273/problem/Q
//
// Input
//   Line 1: n m (1 <= n, m <= 1000)
//   Next n lines: a binary string of length m ('0' and '1')

use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut tokens: Vec<String> = Vec::new();
    for line in stdin.lock().lines() {
        tokens.extend(line.unwrap().split_whitespace().map(|t| t.to_string()));
    }

    let mut it = tokens.iter();
    let n: usize = it.next().expect("missing n").parse().unwrap();
    let m: usize = it.next().expect("missing m").parse().unwrap();
    let grid: Vec<String> = (0..n)
        .map(|_| it.next().expect("missing grid row").clone())
        .collect();

    let _ = (&grid, n, m);

    // TODO: solve
}
