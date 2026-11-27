// G. Frog Jump I
// https://codeforces.com/group/DNruwPkRNA/contest/735711/problem/G
//
// Input
//   Line 1: n (1 <= n <= 2e5)
//   Line 2: n integers h1 .. hn (1 <= hi <= 1e9)

use std::io::{self, BufRead};

fn frog_climb(pos: usize, arr: &Vec<i64>, n: usize, dp_arr: &mut Vec<i64>) -> i64 {
    // println!("{:?}", dp_arr);
    if pos > n {
        return i64::MAX;
    }
    if pos == n {
        return 0;
    }

    if dp_arr[pos] !=-1 {
        return dp_arr[pos];
    }

    let ans1 = (arr[pos].abs_diff(arr[pos + 1]) as i64).saturating_add(frog_climb(pos+1, arr, n, dp_arr));
    let ans2 = (arr[pos].abs_diff(arr[pos + 2]) as i64).saturating_add(frog_climb(pos+2, arr, n, dp_arr));
    dp_arr[pos] = ans1.min(ans2);
    dp_arr[pos]
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n
    let first = lines.next().expect("missing first line").unwrap();
    let n: usize = first.trim().parse().unwrap();

    // Line 2 (and any following lines, in case it wraps): the n heights.
    let mut h: Vec<i64> = Vec::with_capacity(n);
    while h.len() < n {
        let line = lines.next().expect("not enough heights").unwrap();
        h.extend(
            line.split_whitespace()
                .map(|t| t.parse::<i64>().unwrap()),
        );
    }
    h.push(i64::MAX);
    h.push(i64::MAX);
    let mut dp_arr = vec![-1;n];
    println!("{}", frog_climb(0, &h, n-1, &mut dp_arr))
}
