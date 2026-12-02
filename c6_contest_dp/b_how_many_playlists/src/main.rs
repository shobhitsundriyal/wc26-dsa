// B. How Many Playlists?
// https://codeforces.com/group/DNruwPkRNA/contest/737056/problem/B
//
// Input
//   Line 1: n (0 <= n <= 1e6)
const MOD: i64 = 1000000007;

use std::io::{self, BufRead};
fn playlist(i: usize, n: usize, a: &Vec<i64>, dp_arr: &mut Vec<i64>) -> i64{
    if i >= n {
        return 0;
    }

    if dp_arr[i] != -1 {
        return dp_arr[i];
    }
    //dont take
    let ans1 = playlist(i+1, n, a, dp_arr); 

    //take
    let ans2 = 1 + playlist(i+2, n, a, dp_arr);

    dp_arr[i] = (ans1 + ans2) % MOD;
    dp_arr[i]
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n
    let first = lines.next().expect("missing first line").unwrap();
    let n: usize = first.trim().parse().unwrap();

    let a = vec![1;n];
    let mut dp_arr = vec![-1;n];
    println!("{}", playlist(0, n, &a, &mut dp_arr) + 1)
}
