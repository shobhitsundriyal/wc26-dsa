// G. Shortest Common Supersequence Length
// https://codeforces.com/group/DNruwPkRNA/contest/736084/problem/G
//
// Input
//   Line 1: s1 (1 <= |s1| <= 500)
//   Line 2: s2 (1 <= |s2| <= 500)
//   Both strings consist of uppercase and lowercase English letters.

use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: s1
    let s1 = lines
        .next()
        .expect("missing first string")
        .unwrap()
        .trim()
        .to_string();

    // Line 2: s2
    let s2 = lines
        .next()
        .expect("missing second string")
        .unwrap()
        .trim()
        .to_string();

    let _ = (&s1, &s2);

    // TODO: solve
}
