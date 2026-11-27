// D. Min Cost to Climb Stairs
// https://codeforces.com/group/DNruwPkRNA/contest/735711/problem/D
//
// Input
//   Line 1: n (1 <= n <= 1e6)
//   Line 2: n integers a1 .. an (1 <= ai <= 1e9)

use std::{io::{self, BufRead}, process::exit};

fn min_cost_climb (pos: usize, n: usize, dp_arr: &mut Vec<u64>, cost_arr: &Vec<u64>) -> u64 {
    println!("{} {:?}", pos, dp_arr);
    if pos > n {
        return 0;
    } 
    if pos == n {
        return 0;
    }

    if dp_arr[pos] != 0 {
        return dp_arr[pos];
    }

    // jump of 1
    let ans1 = min_cost_climb(pos+1, n, dp_arr, cost_arr) + cost_arr[pos];

    // jump of 2
    let ans2 = min_cost_climb(pos+2, n, dp_arr, cost_arr) + cost_arr[pos];

    dp_arr[pos] = ans1.min(ans2);
    dp_arr[pos]
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n
    let first = lines.next().expect("missing first line").unwrap();
    let n: usize = first.trim().parse().unwrap();

    // Line 2 (and any following lines, in case it wraps): the n costs.
    let mut a: Vec<u64> = Vec::with_capacity(n);
    while a.len() < n {
        let line = lines.next().expect("not enough costs").unwrap();
        a.extend(
            line.split_whitespace()
                .map(|t| t.parse::<u64>().unwrap()),
        );
    }
    if a.len() == 1 {
        println!("{}", a[0]);
        exit(0);
    }
    a.insert(0, 0);
    a.push(0);
    let mut dp_arr = vec![0; n+2];
    // dp_arr.push(0);
    // dp_arr.insert(0, 0);
    println!("{}", min_cost_climb(0, n+2, &mut dp_arr, &a));
}
