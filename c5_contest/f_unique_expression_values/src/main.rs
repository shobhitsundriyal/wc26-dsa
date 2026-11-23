// F. Unique Expression Values
// Contest V starter code:
// https://gist.github.com/DhruvPasricha/2e341a970246b18adf400e0ba3f274f7
//
// Input
//   Line 1: n
//   Line 2: n integers a1 .. an

use std::{collections::HashSet, io::{self, BufRead}};

fn expression(arr: &[i64], idx: usize, mut current: i64, ans: &mut HashSet<i64>, n: usize) {
    if idx == n {
        ans.insert(current);
        return;
    }

    current += arr[idx];
    expression(arr, idx+1, current, ans, n);
    current -= arr[idx];

    current -= arr[idx];
    expression(arr, idx+1, current, ans, n);
    current += arr[idx];
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n
    let first = lines.next().expect("missing first line").unwrap();
    let n: usize = first.trim().parse().unwrap();

    // Line 2 (and any following lines, in case it wraps): the n values.
    let mut a: Vec<i64> = Vec::with_capacity(n);
    while a.len() < n {
        let line = lines.next().expect("not enough array values").unwrap();
        a.extend(
            line.split_whitespace()
                .map(|t| t.parse::<i64>().unwrap()),
        );
    }

    let mut ans: HashSet<i64> = HashSet::new();
    let current = a[0];

    expression(&a, 1, current, &mut ans, n);
    println!("{}", ans.len());
}
