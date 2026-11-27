// B. Nth Tribonacci
// https://codeforces.com/group/DNruwPkRNA/contest/735711/problem/B
//
// Input
//   Line 1: n (0 <= n <= 1e6)

use std::io::{self, BufRead};
const MOD: i64 = 1_000_000_007;

fn trib(n: usize, mem: &mut Vec<i64>) -> usize {
    if n==0 {
        return  0;
    }
    if n==1 {
        return 1;
    }
    if n==2 {
        return 1;
    }

    if mem[n] != -1 {
        return mem[n] as usize;
    }

    mem[n] = (trib(n-3, mem) + trib(n-2, mem) + trib(n-1, mem)) as i64 % MOD;
    mem[n] as usize
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n
    let first = lines.next().expect("missing first line").unwrap();
    let n: usize = first.trim().parse().unwrap();

    let mut mem: Vec<i64> = vec![-1;n+1];

    println!("{}", trib(n, &mut mem));
}
