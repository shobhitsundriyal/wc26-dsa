// H. Frog Jump II
// https://codeforces.com/group/DNruwPkRNA/contest/735711/problem/H
//
// Input
//   Line 1: n k (2 <= n <= 2e5, 1 <= k <= 100)
//   Line 2: n integers h1 .. hn (1 <= hi <= 1e9)

use std::io::{self, BufRead};

fn frog_climb(pos: usize, arr: &Vec<i64>, n: usize, dp_arr: &mut Vec<i64>, max_jump: usize) -> i64 {
    // println!("{:?}", dp_arr);
    if pos > n {
        return i64::MAX;
    }
    if pos == n {
        return 0;
    }

    if dp_arr[pos] !=-1 {
        return dp_arr[pos];
    }

    let mut answers: Vec<i64> = vec![];
    for i in 1..=max_jump {
        let ans = if pos + i > n { i64::MAX } else {(arr[pos].abs_diff(arr[pos + i]) as i64).saturating_add(frog_climb(pos+i, arr, n, dp_arr, max_jump))};
        answers.push(ans);
    }
    dp_arr[pos] = *answers.iter().min().unwrap();
    dp_arr[pos]
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n k
    let first = lines.next().expect("missing first line").unwrap();
    let mut first = first.split_whitespace();

    let n: usize = first.next().unwrap().parse().unwrap();
    let k: usize = first.next().unwrap().parse().unwrap();

    // Line 2 (and any following lines, in case it wraps): the n heights.
    let mut h: Vec<i64> = Vec::with_capacity(n);
    while h.len() < n {
        let line = lines.next().expect("not enough heights").unwrap();
        h.extend(
            line.split_whitespace()
                .map(|t| t.parse::<i64>().unwrap()),
        );
    }

    let mut dp_arr = vec![-1;n];
    println!("{}", frog_climb(0, &h, n-1, &mut dp_arr, k))
}
