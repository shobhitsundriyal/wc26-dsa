// F. Distinct Subsequences
// https://codeforces.com/group/DNruwPkRNA/contest/736084/problem/F
//
// Input
//   Line 1: s (1 <= |s| <= 1000)
//   Line 2: t (1 <= |t| <= 1000)
//   Both strings consist of lowercase English letters.

use std::io::{self, BufRead};

fn max_subseq(i: usize, j: usize, s: &[u8], t: &[u8], dp_arr: &mut Vec<Vec<i64>>) -> i64 {
    if j == t.len() { // this base case should come first
        return 1;
    }
    if i == s.len() {
        return 0;
    }

    if dp_arr[i][j] != -1 {
        return dp_arr[i][j];
    }
    // not take from s
    let a1 = max_subseq(i+1, j, s, t, dp_arr);

    //take from s
    let mut a2 =0;
    if s[i] == t[j] {
        a2 = max_subseq(i+1, j+1, s, t, dp_arr);
    }

    dp_arr[i][j] = a1 + a2;
    dp_arr[i][j]
    
}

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

    let mut dp_arr = vec![vec![-1; t.len()]; s.len()];
    let ans = max_subseq(0, 0, s.as_bytes(), t.as_bytes(), &mut dp_arr);
    println!("{ans}");
}
