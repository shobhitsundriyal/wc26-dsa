// E. Buy & Sell Stock: Unlimited Transactions + Fee
// https://codeforces.com/group/DNruwPkRNA/contest/736089/problem/E
//
// Input
//   Line 1: n f (1 <= n <= 5e4, 0 <= f < 5e4)
//   Line 2: n integers a1 .. an (1 <= ai < 5e4)

use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n f
    let first = lines.next().expect("missing first line").unwrap();
    let mut first = first.split_whitespace();

    let n: usize = first.next().unwrap().parse().unwrap();
    let f: u64 = first.next().unwrap().parse().unwrap();

    // Line 2 (and any following lines, in case it wraps): the n prices.
    let mut a: Vec<u64> = Vec::with_capacity(n);
    while a.len() < n {
        let line = lines.next().expect("not enough prices").unwrap();
        a.extend(
            line.split_whitespace()
                .map(|t| t.parse::<u64>().unwrap()),
        );
    }

    let _ = (&a, f);

    // TODO: solve
}
