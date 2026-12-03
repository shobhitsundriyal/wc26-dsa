// D. Edit Distance
// https://codeforces.com/group/DNruwPkRNA/contest/736084/problem/D
//
// Input
//   Line 1: s (1 <= |s| <= 1000)
//   Line 2: t (1 <= |t| <= 1000)
//   Both strings consist of lowercase English letters.

use std::io::{self, BufRead};

fn edit_distance(i: usize, j: usize, s: &[u8], t: &[u8], dp_arr: &mut Vec<Vec<i64>>) -> i64 {
    // If one string is exhausted, the rest of the other must be
    // inserted (or deleted), one operation per remaining character.
    if i == s.len() {
        return (t.len() - j) as i64;
    }
    if j == t.len() {
        return (s.len() - i) as i64;
    }

    if dp_arr[i][j] != -1 {
        return dp_arr[i][j];
    }

    if s[i] == t[j] {
        // Characters match, nothing to do here.
        edit_distance(i + 1, j + 1, s, t, dp_arr)
    } else {
        let delete = edit_distance(i + 1, j, s, t, dp_arr);
        let insert = edit_distance(i, j + 1, s, t, dp_arr);
        let replace = edit_distance(i + 1, j + 1, s, t, dp_arr);
        dp_arr[i][j] = 1 + delete.min(insert).min(replace);
        dp_arr[i][j]
    }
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
    let ans = edit_distance(0, 0, s.as_bytes(), t.as_bytes(), &mut dp_arr);
    println!("{ans}");
}
