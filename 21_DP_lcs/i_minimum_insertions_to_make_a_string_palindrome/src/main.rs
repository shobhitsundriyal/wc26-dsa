// I. Minimum Insertions to Make a String Palindrome
// https://codeforces.com/group/DNruwPkRNA/contest/736084/problem/I
//
// Input
//   Line 1: s (1 <= |s| <= 1000)
//   The string consists only of lowercase English letters.

use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: s
    let s = lines
        .next()
        .expect("missing string")
        .unwrap()
        .trim()
        .to_string();

    let _ = &s;

    // TODO: solve
}
