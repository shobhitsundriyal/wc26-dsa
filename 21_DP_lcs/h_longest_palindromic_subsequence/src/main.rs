// H. Longest Palindromic Subsequence
// https://codeforces.com/group/DNruwPkRNA/contest/736084/problem/H
//
// Input
//   Line 1: s (1 <= |s| <= 1000)
//   The string consists only of lowercase English letters.

use std::io::{self, BufRead};

fn lps(i: usize, j: usize, s: &[u8], dp_arr: &mut Vec<Vec<i64>>) -> i64 {
    if j == i {
        return 1;
    }
    if i > j {
        return 0;
    }

    if dp_arr[i][j] != -1 {
        return dp_arr[i][j];
    }

    //charecters match
    let mut ans =0;
    if s[i] == s[j] {
        ans = 2 + lps(i+1, j-1, s, dp_arr);
    } else {
        // chars dont match 
        let a1 = lps(i+1, j, s, dp_arr); // move with i
        let a2 = lps(i, j-1, s, dp_arr); // move with j
        ans = a1.max(a2);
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
        .expect("missing string")
        .unwrap()
        .trim()
        .to_string();

    let mut dp_arr = vec![vec![-1; s.len()]; s.len()];
    let ans = lps(0, s.len()-1, s.as_bytes(), &mut dp_arr);
    println!("{ans}");
}
