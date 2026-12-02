// D. Buy and Sell Stocks (Wallet)
// https://codeforces.com/group/DNruwPkRNA/contest/737056/problem/D
//
// Input
//   Line 1: n w (1 <= n <= 100, 1 <= w <= 100)
//   Line 2: n integers prices0 .. pricesn-1 (1 <= pricei <= 100)

use std::io::{self, BufRead};

fn stock(i: usize, n:usize, transaction: usize, prices: &Vec<i64>, dp_arr: &mut Vec<Vec<Vec<i64>>>, curr_balance: i64) -> i64 {
    if i==n {
        return 0;
    }

    if dp_arr[i][transaction][curr_balance as usize] != -1 {
        return dp_arr[i][transaction][curr_balance as usize];
    }
    //do nothing
    let ans1 = stock(i+1, n, transaction, prices, dp_arr, curr_balance);

    //do transaction
    let ans2 = if transaction == 0 && curr_balance >= prices[i] {
        stock(i+1, n, 1, prices, dp_arr, curr_balance - prices[i]) - prices[i]
    } else if transaction == 1{
        stock(i+1, n, 0, prices, dp_arr, curr_balance + prices[i]) + prices[i]
    } else {
        0
    };

    dp_arr[i][transaction][curr_balance as usize] = ans1.max(ans2);
    dp_arr[i][transaction][curr_balance as usize]
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n w
    let first = lines.next().expect("missing first line").unwrap();
    let mut first = first.split_whitespace();

    let n: usize = first.next().unwrap().parse().unwrap();
    let w: i64 = first.next().unwrap().parse().unwrap();

    // Line 2 (and any following lines, in case it wraps): the n prices.
    let mut prices: Vec<i64> = Vec::with_capacity(n);
    while prices.len() < n {
        let line = lines.next().expect("not enough prices").unwrap();
        prices.extend(
            line.split_whitespace()
                .map(|t| t.parse::<i64>().unwrap()),
        );
    }   
    let sum = prices.iter().sum::<i64>() as usize;

    let mut dp_arr = vec![vec![vec![-1; w as usize+sum+1];2];n];
    println!("{}", stock(0, n, 0, &prices, &mut dp_arr, w) + w)
}
