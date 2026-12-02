// C. LCS of Three Strings
// https://codeforces.com/group/DNruwPkRNA/contest/736084/problem/C
//
// Input
//   Line 1: s1 (1 <= |s1| <= 100)
//   Line 2: s2 (1 <= |s2| <= 100)
//   Line 3: s3 (1 <= |s3| <= 100)
//   Each string may contain uppercase/lowercase letters and digits.

use std::io::{self, BufRead};

fn lcs(i: usize, j:usize, k: usize, s:&String, t: &String, u: &String, dp_arr: &mut Vec<Vec<Vec<i64>>>) -> i64 {
    if i == s.len() || j == t.len() || k == u.len() {
        return 0;
    }

    if dp_arr[i][j][k] != -1 {
        return dp_arr[i][j][k];
    }

    let mut ans = 0;
    if s.chars().nth(i) == t.chars().nth(j) &&  s.chars().nth(i) == u.chars().nth(k){
        ans = 1 + lcs(i+1, j+1, k+1, s, t, u, dp_arr);
    } else {
        let a1 = lcs(i+1, j, k, s, t, u, dp_arr);
        let a2 = lcs(i, j+1, k, s, t, u, dp_arr);
        let a3 = lcs(i, j, k+1, s, t, u, dp_arr);
        ans = (a1.max(a2)).max(a3)
    }
    dp_arr[i][j][k] = ans;
    dp_arr[i][j][k]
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

    // Line 3: s3
    let s3 = lines
        .next()
        .expect("missing third string")
        .unwrap()
        .trim()
        .to_string();

    let mut dp_arr = vec![vec![vec![-1; s3.len()]; s2.len()]; s1.len()];
    let a = lcs(0, 0, 0,&s1, &s2, &s3,&mut dp_arr);
    println!("{a}");
}
