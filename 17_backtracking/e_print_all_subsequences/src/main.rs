// E. Print All Subsequences
// https://codeforces.com/group/DNruwPkRNA/contest/733753/problem/E
//
// Input
//   Line 1: n (1 <= n <= 15)
//   Line 2: n distinct integers a1 .. an (1 <= ai <= 1000)

use std::io::{self, BufRead};

fn subseq(i: usize, n: usize, arr: &Vec<i64>, curr: &mut Vec<i64>) {
    if i == n {
        curr.iter().for_each(|e| print!("{e} "));
        println!();
        return;
    }

    curr.push(arr[i]);
    subseq(i+1, n, arr, curr);
    curr.pop();

    subseq(i + 1, n, arr, curr);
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
    let mut curr: Vec<i64> = vec![];

    subseq(0, n, &a, &mut curr);
}
