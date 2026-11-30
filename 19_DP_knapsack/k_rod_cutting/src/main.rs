// K. Rod Cutting
// https://codeforces.com/group/DNruwPkRNA/contest/736079/problem/K
//
// Input
//   Line 1: n (1 <= n <= 1000)
//   Line 2: n integers price1 .. pricen (1 <= pricei <= 1e6)

use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n
    let first = lines.next().expect("missing first line").unwrap();
    let n: usize = first.trim().parse().unwrap();

    // Line 2 (and any following lines, in case it wraps): the n prices.
    let mut price: Vec<u64> = Vec::with_capacity(n);
    while price.len() < n {
        let line = lines.next().expect("not enough prices").unwrap();
        price.extend(
            line.split_whitespace()
                .map(|t| t.parse::<u64>().unwrap()),
        );
    }

    let _ = &price;

    // TODO: solve
}
