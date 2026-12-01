// B. Buy & Sell Stock: 2 Transactions
// https://codeforces.com/group/DNruwPkRNA/contest/736089/problem/B
//
// Input
//   Line 1: n (1 <= n <= 1e5)
//   Line 2: n integers a1 .. an (0 <= ai <= 1e5)

use std::io::{self, BufRead};

fn stocks(i: usize, n:usize, a: &Vec<i64>, transaction: usize, dp_arr: &mut Vec<Vec<i64>>) -> i64 {
    if i==n || transaction == 4 {
        return 0;
    }

    if dp_arr[i][transaction] != -1{
        return dp_arr[i][transaction];
    }

    // do nothing
    let a1 = stocks(i+1, n, a, transaction, dp_arr);
    
    // do transaction
    let a2: i64 = if transaction.is_multiple_of(2) {//buy
        stocks(i+1, n, a, transaction + 1, dp_arr)- a[i]
    } else {
        stocks(i+1, n, a, transaction + 1, dp_arr) + a[i]
    };
    
    dp_arr[i][transaction] = a1.max(a2);
    dp_arr[i][transaction]
}
fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n
    let first = lines.next().expect("missing first line").unwrap();
    let n: usize = first.trim().parse().unwrap();

    // Line 2 (and any following lines, in case it wraps): the n prices.
    let mut a: Vec<i64> = Vec::with_capacity(n);
    while a.len() < n {
        let line = lines.next().expect("not enough prices").unwrap();
        a.extend(
            line.split_whitespace()
                .map(|t| t.parse::<i64>().unwrap()),
        );
    }

    let mut  dp_arr = vec![vec![-1;4];n];
    let ans = stocks(0, n, &a, 0, &mut dp_arr);
    println!("{ans}");
}
