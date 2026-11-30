// D. Count Subset Sum
// https://codeforces.com/group/DNruwPkRNA/contest/736079/problem/D
//
// Input
//   Line 1: n s (1 <= n <= 1e3, 0 <= s <= 1e3)
//   Line 2: n integers a1 .. an (0 <= ai <= 1e3)
const MOD: u64 = 1000000007;

use std::io::{self, BufRead};

fn count_subset (i: usize, n:usize, curr_sum: u64, target_sum: u64, a: &Vec<u64>, dp_arr: &mut Vec<Vec<i64>>) -> u64 {

    if i == n {
        return if curr_sum == target_sum {1} else {0};
    }

    if dp_arr[i][curr_sum as usize] != -1 {
        return dp_arr[i][curr_sum as usize] as u64;
    }

    // don't take in subset 
    let a1 = count_subset(i+1, n, curr_sum, target_sum, a, dp_arr);

    // take in subset
    let mut a2 = 0;
    if curr_sum + a[i] <= target_sum {
        a2 = count_subset(i+1, n, curr_sum+a[i], target_sum, a, dp_arr);
    }
    
    dp_arr[i][curr_sum as usize] = ((a1+a2) % MOD) as i64;
    dp_arr[i][curr_sum as usize] as u64
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n s
    let first = lines.next().expect("missing first line").unwrap();
    let mut first = first.split_whitespace();

    let n: usize = first.next().unwrap().parse().unwrap();
    let s: u64 = first.next().unwrap().parse().unwrap();

    // Line 2 (and any following lines, in case it wraps): the n values.
    let mut a: Vec<u64> = Vec::with_capacity(n);
    while a.len() < n {
        let line = lines.next().expect("not enough array values").unwrap();
        a.extend(
            line.split_whitespace()
                .map(|t| t.parse::<u64>().unwrap()),
        );
    }

    let mut dp_arr = vec![vec![-1; s as usize+1]; n];
    println!("{}", count_subset(0, n, 0, s, &a, &mut dp_arr))
}
