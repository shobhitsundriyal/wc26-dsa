// C. LCS of Three Strings
// https://codeforces.com/group/DNruwPkRNA/contest/736084/problem/C
//
// Input
//   Line 1: s1 (1 <= |s1| <= 100)
//   Line 2: s2 (1 <= |s2| <= 100)
//   Line 3: s3 (1 <= |s3| <= 100)
//   Each string may contain uppercase/lowercase letters and digits.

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

    // Line 3: s3
    let s3 = lines
        .next()
        .expect("missing third string")
        .unwrap()
        .trim()
        .to_string();

    let _ = (&s1, &s2, &s3);

    // TODO: solve
}
