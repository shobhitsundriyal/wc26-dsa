// F. Subsequences With Sum K
// https://codeforces.com/group/DNruwPkRNA/contest/733753/problem/F
//
// Input
//   Line 1: n k (1 <= n <= 16, -1e9 <= k <= 1e9)
//   Line 2: n integers a1 .. an (-1e9 <= ai <= 1e9)

use std::io::{self, BufRead};

fn subseq(i: usize, n: usize, arr: &Vec<i64>, curr: &mut Vec<i64>, k:i64, ans: &mut Vec<Vec<i64>>) {
    // println!("{}: {} : {:?}", i,n, curr);
    if i== n {
        let sum = curr.iter().sum::<i64>();
        if sum == k {
            // curr.iter().for_each(|e| print!("{e} "));
            // println!();
            ans.push(curr.clone());
        }
        return;
    }

    curr.push(arr[i]);
    subseq(i+1, n, arr, curr, k, ans);
    curr.pop();

    subseq(i + 1, n, arr, curr, k, ans);
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n k
    let first = lines.next().expect("missing first line").unwrap();
    let mut first = first.split_whitespace();

    let n: usize = first.next().unwrap().parse().unwrap();
    let k: i64 = first.next().unwrap().parse().unwrap();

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
    let mut ans: Vec<Vec<i64>> = vec![];

    subseq(0, n, &a, &mut curr, k, &mut ans);

    println!("{}", ans.len());
    ans.iter().for_each(|sub| {
        sub.iter().for_each(|e| print!("{e} "));
        println!();
    });
}
