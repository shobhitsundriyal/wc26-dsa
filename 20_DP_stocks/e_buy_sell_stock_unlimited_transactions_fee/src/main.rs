// E. Buy & Sell Stock: Unlimited Transactions + Fee
// https://codeforces.com/group/DNruwPkRNA/contest/736089/problem/E
//
// Input
//   Line 1: n f (1 <= n <= 5e4, 0 <= f < 5e4)
//   Line 2: n integers a1 .. an (1 <= ai < 5e4)

use std::io::{self, BufRead};

fn stocks(i: usize, n:usize, a: &Vec<i64>, transaction: usize, dp_arr: &mut Vec<Vec<i64>>, fee: i64) -> i64 {
    if i==n {
        return 0;
    }

    if dp_arr[i][transaction] != -1{
        return dp_arr[i][transaction];
    }

    // do nothing
    let a1 = stocks(i+1, n, a, transaction, dp_arr, fee);
    
    // do transaction
    let a2: i64 = if transaction == 0 {//buy
        stocks(i+1, n, a, 1, dp_arr, fee)- a[i]
    } else {
        stocks(i+1, n, a, 0, dp_arr, fee) + a[i] - fee
    };
    
    dp_arr[i][transaction] = a1.max(a2);
    dp_arr[i][transaction]
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n f
    let first = lines.next().expect("missing first line").unwrap();
    let mut first = first.split_whitespace();

    let n: usize = first.next().unwrap().parse().unwrap();
    let f: i64 = first.next().unwrap().parse().unwrap();

    // Line 2 (and any following lines, in case it wraps): the n prices.
    let mut a: Vec<i64> = Vec::with_capacity(n);
    while a.len() < n {
        let line = lines.next().expect("not enough prices").unwrap();
        a.extend(
            line.split_whitespace()
                .map(|t| t.parse::<i64>().unwrap()),
        );
    }

    let mut  dp_arr = vec![vec![-1;2];n];
    let ans = stocks(0, n, &a, 0, &mut dp_arr, f);
    println!("{ans}");
}
