// A. Is Subsequence
// https://codeforces.com/group/DNruwPkRNA/contest/736084/problem/A
//
// Input
//   Line 1: s (1 <= |s| <= 100)
//   Line 2: t (1 <= |t| <= 1e4)
//   Both strings consist of lowercase English letters.

use std::io::{self, BufRead};

fn lcs(i: usize, j:usize, s:&String, t: &String, dp_arr: &mut Vec<Vec<i64>>) -> i64 {
    if i == s.len() || j == t.len() {
        return 0;
    }

    if dp_arr[i][j] != -1 {
        return dp_arr[i][j];
    }

    let mut ans = 0;
    if s.chars().nth(i) == t.chars().nth(j) {
        ans = 1 + lcs(i+1, j+1, s, t, dp_arr);
    } else {
        let a1 = lcs(i+1, j, s, t, dp_arr);
        let a2 = lcs(i, j+1, s, t, dp_arr);
        ans = a1.max(a2)
    }
    dp_arr[i][j] = ans;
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
    let lcs_len = lcs(0, 0, &s, &t, &mut dp_arr);
    
    if lcs_len == s.len() as i64 {
        println!("YES");
    } else {
        println!("NO");
    }
}
