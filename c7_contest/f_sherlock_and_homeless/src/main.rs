// F. Sherlock and Homeless
// https://codeforces.com/group/DNruwPkRNA/contest/740939/problem/F
//
// Input (template driver)
//   Line 1: x y z (operation costs)
//   Line 2: a b (the two strings)

use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut tokens: Vec<String> = Vec::new();
    for line in stdin.lock().lines() {
        tokens.extend(line.unwrap().split_whitespace().map(|t| t.to_string()));
    }

    let mut it = tokens.iter();
    let x: u64 = it.next().expect("missing x").parse().unwrap();
    let y: u64 = it.next().expect("missing y").parse().unwrap();
    let z: u64 = it.next().expect("missing z").parse().unwrap();
    let a = it.next().expect("missing string a").clone();
    let b = it.next().expect("missing string b").clone();

    let _ = (x, y, z, &a, &b);

    // TODO: solve (minCost)
}
