// K. Permutations
// https://codeforces.com/group/DNruwPkRNA/contest/733753/problem/K
//
// Input
//   Line 1: n (1 <= n <= 6)
//   Line 2: n distinct integers a1 .. an (-10 <= ai <= 10)

use std::io::{self, BufRead};

fn permute(
    i: usize,
    n: usize,
    a: &Vec<i64>,
    used: &mut Vec<bool>,
    curr: &mut Vec<i64>,
    ans: &mut Vec<Vec<i64>>,
) {
    if i == n {
        ans.push(curr.clone());
        return;
    }

    for j in 0..n {
        if used[j] {
            continue;
        }

        used[j] = true;
        curr.push(a[j]);
        permute(i + 1, n, a, used, curr, ans);
        curr.pop();
        used[j] = false;
    }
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

    let mut used: Vec<bool> = vec![false; n];
    let mut curr: Vec<i64> = vec![];
    let mut ans: Vec<Vec<i64>> = vec![];

    permute(0, n, &a, &mut used, &mut curr, &mut ans);

    println!("{}", ans.len());
    ans.iter().for_each(|perm| {
        perm.iter().for_each(|e| print!("{e} "));
        println!();
    });
}
