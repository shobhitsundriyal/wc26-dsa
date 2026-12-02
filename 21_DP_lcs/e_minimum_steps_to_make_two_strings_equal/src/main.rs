// E. Minimum Steps to Make Two Strings Equal
// https://codeforces.com/group/DNruwPkRNA/contest/736084/problem/E
//
// Input
//   Line 1: s (1 <= |s| <= 1000)
//   Line 2: t (1 <= |t| <= 1000)
//   Both strings consist of lowercase English letters.

use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: s
    let s = lines
        .next()
        .expect("missing first string")
        .unwrap()
        .trim()
        .to_string();

    // Line 2: t
    let t = lines
        .next()
        .expect("missing second string")
        .unwrap()
        .trim()
        .to_string();

    let _ = (&s, &t);

    // TODO: solve
}
