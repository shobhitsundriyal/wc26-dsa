// G. Target Sum
// https://codeforces.com/group/DNruwPkRNA/contest/736079/problem/G
//
// Input
//   Line 1: n target (1 <= n <= 20, -1000 <= target <= 1000)
//   Line 2: n integers a1 .. an (0 <= ai <= 1000)

use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n target
    let first = lines.next().expect("missing first line").unwrap();
    let mut first = first.split_whitespace();

    let n: usize = first.next().unwrap().parse().unwrap();
    let target: i64 = first.next().unwrap().parse().unwrap();

    // Line 2 (and any following lines, in case it wraps): the n values.
    let mut a: Vec<u64> = Vec::with_capacity(n);
    while a.len() < n {
        let line = lines.next().expect("not enough array values").unwrap();
        a.extend(
            line.split_whitespace()
                .map(|t| t.parse::<u64>().unwrap()),
        );
    }

    let _ = (&a, target);

    // TODO: solve
}
