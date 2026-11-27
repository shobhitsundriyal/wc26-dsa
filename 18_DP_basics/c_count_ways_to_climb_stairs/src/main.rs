// C. Count Ways to Climb Stairs
// https://codeforces.com/group/DNruwPkRNA/contest/735711/problem/C
//
// Input
//   Line 1: n (1 <= n <= 1e6)

const MOD:usize = 1000000007; 
use std::io::{self, BufRead};
fn count_climb (pos: usize, n: usize, dp_arr: &mut Vec<usize>) -> usize {
    if pos > n {
        return 0;
    } 
    if pos == n {
         return 1;
    }

    if dp_arr[pos] != 0 {
        return dp_arr[pos];
    }

    // jump of 1
    let ans1 = count_climb(pos+1, n, dp_arr);

    // jump of 2
    let ans2 = count_climb(pos+2, n, dp_arr);

    dp_arr[pos] = (ans1 + ans2) % MOD;
    dp_arr[pos]
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n
    let first = lines.next().expect("missing first line").unwrap();
    let n: usize = first.trim().parse().unwrap();

    let mut dp_arr = vec![0;n];

    println!("{}", count_climb(0, n, &mut dp_arr))
}
