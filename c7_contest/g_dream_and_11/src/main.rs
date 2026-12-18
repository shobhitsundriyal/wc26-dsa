// G. Dream and 11
// https://codeforces.com/group/DNruwPkRNA/contest/740939/problem/G
//
// Input (template driver)
//   Line 1: n (1 <= n <= 2e5)
//   Next: n integers (prices, 0 <= pricei <= 1e9)

use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut tokens: Vec<String> = Vec::new();
    for line in stdin.lock().lines() {
        tokens.extend(line.unwrap().split_whitespace().map(|t| t.to_string()));
    }

    let mut it = tokens.iter();
    let n: usize = it.next().expect("missing n").parse().unwrap();
    let prices: Vec<u64> = (0..n)
        .map(|_| it.next().expect("missing price").parse().unwrap())
        .collect();

    let _ = (&prices, n);

    // TODO: solve (maxProfit)
}
