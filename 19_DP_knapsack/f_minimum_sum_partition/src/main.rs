// F. Minimum Sum Partition
// https://codeforces.com/group/DNruwPkRNA/contest/736079/problem/F
//
// Input
//   Line 1: n (1 <= n <= 200)
//   Line 2: n integers a1 .. an (1 <= ai <= 100)

use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n
    let first = lines.next().expect("missing first line").unwrap();
    let n: usize = first.trim().parse().unwrap();

    // Line 2 (and any following lines, in case it wraps): the n values.
    let mut a: Vec<u64> = Vec::with_capacity(n);
    while a.len() < n {
        let line = lines.next().expect("not enough array values").unwrap();
        a.extend(
            line.split_whitespace()
                .map(|t| t.parse::<u64>().unwrap()),
        );
    }

    let _ = &a;

    // TODO: solve
}
