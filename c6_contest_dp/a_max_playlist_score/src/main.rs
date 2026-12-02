// A. Max Playlist Score
// https://codeforces.com/group/DNruwPkRNA/contest/737056/problem/A
//
// Input
//   Line 1: n (1 <= n <= 2e5)
//   Line 2: n integers a1 .. an (-1e9 <= ai <= 1e9)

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
    let ans2 = a[i] + playlist(i+2, n, a, dp_arr);

    dp_arr[i] = ans1.max(ans2);
    dp_arr[i]
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n
    let first = lines.next().expect("missing first line").unwrap();
    let n: usize = first.trim().parse().unwrap();

    // Line 2 (and any following lines, in case it wraps): the n scores.
    let mut a: Vec<i64> = Vec::with_capacity(n);
    while a.len() < n {
        let line = lines.next().expect("not enough scores").unwrap();
        a.extend(
            line.split_whitespace()
                .map(|t| t.parse::<i64>().unwrap()),
        );
    }

    let mut dp_arr = vec![-1;n];
    println!("{}", playlist(0, n, &a, &mut dp_arr))
}
