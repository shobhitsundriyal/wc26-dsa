// C. Partition Into Equal Sum
// https://codeforces.com/group/DNruwPkRNA/contest/736079/problem/C
//
// Input
//   Line 1: n (1 <= n <= 100)
//   Line 2: n integers a1 .. an (1 <= ai <= 1000)

use std::io::{self, BufRead};
//brute force dp, if we add dp arr it would be 3d
// fn subset_possible (i:usize, n:usize, arr: &Vec<u64>, sum1: u64, sum2: u64) -> bool {
//     if i == n {
//         return sum1 == sum2;
//     }

//     // goto sebset 1
//     let a1 = subset_possible(i+1, n, arr, sum1 + arr[i], sum2);

//     // goto subset 2 
//     let a2 = subset_possible(i+1, n, arr, sum1, sum2 + arr[i]);

//     a1 || a2
// }

fn subset_possible (i:usize, n:usize, arr: &Vec<u64>, sum1: u64, total_sum: u64, dp_arr: &mut Vec<Vec<i64>>) -> bool {
    if i == n {
        let sum2 = total_sum - sum1;
        return sum1 == sum2;
    }

    if dp_arr[i][sum1 as usize] != -1 {
        return dp_arr[i][sum1 as usize] > 0;
    }

    // goto sebset 1
    let a1 = subset_possible(i+1, n, arr, sum1 + arr[i], total_sum, dp_arr);

    // goto subset 2 
    let a2 = subset_possible(i+1, n, arr, sum1, total_sum, dp_arr);

    dp_arr[i][sum1 as usize] = if a1 || a2 {1} else {0};
    dp_arr[i][sum1 as usize] >0
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n
    let first = lines.next().expect("missing first line").unwrap();
    let n: usize = first.trim().parse().unwrap();

    // Line 2 (and any following lines, in case it wraps): the n values.
    let mut a: Vec<u64> = Vec::with_capacity(n);
    while a.len() < n {
        let line = lines.next().expect("not enough array values").unwrap();
        a.extend(
            line.split_whitespace()
                .map(|t| t.parse::<u64>().unwrap()),
        );
    }

    let total = a.iter().sum::<u64>();
    let mut dp_arr = vec![vec![-1; total as usize+1]; n]; 
    let exists = subset_possible(0, n, &a, 0, total, &mut dp_arr);
    if exists {
        println!("YES");
    } else {
        println!("NO");
    }
}
