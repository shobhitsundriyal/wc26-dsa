// G. Shortest Common Supersequence Length
// https://codeforces.com/group/DNruwPkRNA/contest/736084/problem/G
//
// Input
//   Line 1: s1 (1 <= |s1| <= 500)
//   Line 2: s2 (1 <= |s2| <= 500)
//   Both strings consist of uppercase and lowercase English letters.

use std::io::{self, BufRead};

fn super_sep(i: usize, j: usize, s: &[u8], t: &[u8], dp_arr: &mut Vec<Vec<i64>>) -> i64 {
    if j == t.len() {
        return (s.len() - i) as i64;
    }
    if i == s.len() {
        return (t.len() - j) as i64;
    }

    if dp_arr[i][j] != -1 {
        return dp_arr[i][j];
    }

    //charecters match
    let mut ans =0;
    if s[i] == t[j] {
        ans = 1 + super_sep(i+1, j+1, s, t, dp_arr);
    } else {
        // chars dont match 
        let a1 = super_sep(i+1, j, s, t, dp_arr); // move with s
        let a2 = super_sep(i, j+1, s, t, dp_arr); // move with t
        ans = 1 + a1.min(a2);
    }


    dp_arr[i][j] = ans;
    dp_arr[i][j]
    
}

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

    let mut dp_arr = vec![vec![-1; s2.len()]; s1.len()];
    let ans = super_sep(0, 0, s1.as_bytes(), s2.as_bytes(), &mut dp_arr);
    println!("{ans}");
}
