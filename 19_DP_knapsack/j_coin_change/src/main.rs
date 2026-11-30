// J. Coin Change
// https://codeforces.com/group/DNruwPkRNA/contest/736079/problem/J
//
// Input
//   Line 1: n sum (1 <= n <= 1e3, 0 <= sum <= 1e4)
//   Line 2: n integers coins1 .. coinsn (1 <= coinsi <= 1e4)

use std::io::{self, BufRead};
const MAX_INT: usize = 1000000000;
fn coin_change(i:usize, n:usize, coins: &Vec<u64>, x: usize, curr_sum: usize, dp_arr: &mut Vec<Vec<i64>>) -> usize{
    if i == n {
        return  if x == curr_sum { 0 } else {MAX_INT};
    }

    if dp_arr[i][curr_sum] != -1 {
        return dp_arr[i][curr_sum] as usize;
    }

    // don't take
    let a1 = coin_change(i+1, n, coins, x, curr_sum, dp_arr);

    // take
    let mut a2= MAX_INT;
    if curr_sum + coins[i] as usize <= x {
        a2 = 1 + coin_change(i, n, coins, x, curr_sum + coins[i] as usize, dp_arr);
    }
    dp_arr[i][curr_sum] = (a1.min(a2)) as i64;
    dp_arr[i][curr_sum] as usize
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n sum
    let first = lines.next().expect("missing first line").unwrap();
    let mut first = first.split_whitespace();

    let n: usize = first.next().unwrap().parse().unwrap();
    let sum: usize = first.next().unwrap().parse().unwrap();

    // Line 2 (and any following lines, in case it wraps): the n coins.
    let mut coins: Vec<u64> = Vec::with_capacity(n);
    while coins.len() < n {
        let line = lines.next().expect("not enough coins").unwrap();
        coins.extend(
            line.split_whitespace()
                .map(|t| t.parse::<u64>().unwrap()),
        );
    }

    let mut dp_arr = vec![vec![-1; sum+1];n];
    let ans = coin_change(0, n, &coins, sum, 0, &mut dp_arr);
    if ans >= MAX_INT {
        print!("-1");
    } else {
        println!("{ans}");
    }
}
