// C. Buy & Sell Stock: K Transactions
// https://codeforces.com/group/DNruwPkRNA/contest/736089/problem/C
//
// Input
//   Line 1: n k (1 <= n <= 1000, 1 <= k <= 100)
//   Line 2: n integers a1 .. an (0 <= ai <= 1000)

use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n k
    let first = lines.next().expect("missing first line").unwrap();
    let mut first = first.split_whitespace();

    let n: usize = first.next().unwrap().parse().unwrap();
    let k: usize = first.next().unwrap().parse().unwrap();

    // Line 2 (and any following lines, in case it wraps): the n prices.
    let mut a: Vec<u64> = Vec::with_capacity(n);
    while a.len() < n {
        let line = lines.next().expect("not enough prices").unwrap();
        a.extend(
            line.split_whitespace()
                .map(|t| t.parse::<u64>().unwrap()),
        );
    }

    let _ = (&a, k);

    // TODO: solve
}
