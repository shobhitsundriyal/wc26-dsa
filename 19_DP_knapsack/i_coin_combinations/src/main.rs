// I. Coin Combinations
// https://codeforces.com/group/DNruwPkRNA/contest/736079/problem/I
//
// Input
//   Line 1: n x (1 <= n <= 100, 1 <= x <= 1e5)
//   Line 2: n distinct integers c1 .. cn (1 <= ci <= 1e5)

const MOD : usize= 1000000007;
use std::{io::{self, BufRead}};
fn count_combinations(i:usize, n:usize, coins: &Vec<u64>, x: usize, curr_sum: usize, dp_arr: &mut Vec<Vec<i64>>) -> usize{
    if i == n {
        return  if x == curr_sum { 1 } else {0};
    }
    if curr_sum > x {
        return 0;
    }
    if curr_sum == x {
        return 1;
    }
    if dp_arr[i][curr_sum] != -1 {
        return dp_arr[i][curr_sum] as usize;
    }

    // don't take
    let a1 = count_combinations(i+1, n, coins, x, curr_sum, dp_arr);

    // take
    let mut a2= 0;
    if a2 + coins[i] as usize <= x { //this is definitely wrong check but got accepted, why(it made extra recusive calls but would cathced by line 14 anyways)
        a2 = count_combinations(i, n, coins, x, curr_sum + coins[i] as usize, dp_arr);
    }
    dp_arr[i][curr_sum] = ((a1 + a2)%MOD) as i64;
    dp_arr[i][curr_sum] as usize
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n x
    let first = lines.next().expect("missing first line").unwrap();
    let mut first = first.split_whitespace();

    let n: usize = first.next().unwrap().parse().unwrap();
    let x: usize = first.next().unwrap().parse().unwrap();

    // Line 2 (and any following lines, in case it wraps): the n coins.
    let mut coins: Vec<u64> = Vec::with_capacity(n);
    while coins.len() < n {
        let line = lines.next().expect("not enough coins").unwrap();
        coins.extend(
            line.split_whitespace()
                .map(|t| t.parse::<u64>().unwrap()),
        );
    }

    let mut dp_arr = vec![vec![-1; x+1];n];
    println!("{}", count_combinations(0, n, &coins, x, 0, &mut dp_arr));
    // dp_arr.iter().for_each(|e| println!("{:?}", e));
}
