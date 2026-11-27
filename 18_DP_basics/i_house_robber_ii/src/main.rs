// I. House Robber II
// https://codeforces.com/group/DNruwPkRNA/contest/735711/problem/I
//
// Input
//   Line 1: n (1 <= n <= 1e6)
//   Line 2: n integers a1 .. an (0 <= ai <= 1e9)

use std::{io::{self, BufRead}, process::exit};

fn rob(pos: usize, arr: &Vec<i64>, n: usize, dp_arr: &mut Vec<i64>) -> i64 {
    // println!("{:?}", dp_arr);
    if pos > n {
        return 0;
    }
    if pos == n {
        return arr[pos];
    }

    if dp_arr[pos] !=-1 {
        return dp_arr[pos];
    }

    let ans1 = arr[pos] + rob(pos+2, arr, n, dp_arr); // rob current and skip one
    let ans2 = rob(pos+1, arr, n, dp_arr); // skip current and and start robing from next one
    dp_arr[pos] = ans1.max(ans2);
    dp_arr[pos]
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n
    let first = lines.next().expect("missing first line").unwrap();
    let n: usize = first.trim().parse().unwrap();

    // Line 2 (and any following lines, in case it wraps): the n amounts.
    let mut a: Vec<i64> = Vec::with_capacity(n);
    while a.len() < n {
        let line = lines.next().expect("not enough amounts").unwrap();
        a.extend(
            line.split_whitespace()
                .map(|t| t.parse::<i64>().unwrap()),
        );
    }
    if n == 1 {
        println!("{}", a[0]);
        exit(0)
    }
    let mut dp_arr = vec![-1;n];
    let a1 = rob(0, &a[0..n-1].to_vec(), n-2, &mut dp_arr);// 0 - n-2, remove last element
    dp_arr = vec![-1;n];
    let a2 = rob(0, &a[1..n].to_vec(), n-2, &mut dp_arr);// 1 - n-1 remove first element
    println!("{}", a1.max(a2));
}
