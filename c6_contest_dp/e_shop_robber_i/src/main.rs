// E. Shop Robber - I
// https://codeforces.com/group/DNruwPkRNA/contest/737056/problem/E
//
// Input
//   Line 1: n w (1 <= n <= 100, 1 <= w <= 1e5)
//   Line 2: n integers w1 .. wn (1 <= wi <= 1e5)
//   Line 3: n integers v1 .. vn (1 <= vi <= 1e5)
//   Line 4: k (0 <= k <= n) — number of special items
//   Line 5: k distinct integers — 1-based indices of special items

use std::io::{self, BufRead};

fn rob(i: usize, n:usize, w: &Vec<i64>, v: &Vec<i64>, curr_w: i64, target: i64, special: &Vec<usize>, dp_arr: &mut Vec<Vec<i64>>) -> i64 {
    if i==n {
        return 0;
    }

    if dp_arr[i][curr_w as usize] != -1 {
        return dp_arr[i][curr_w as usize];
    }

    let is_special = special.contains(&(i + 1));
    //dont take
    let ans1 = if !is_special {rob(i+1, n, w, v, curr_w, target, special, dp_arr)} else {
        i64::MIN
    };

    // take
    let mut ans2= i64::MIN;
    if curr_w + w[i] <= target {
        ans2 = v[i] + rob(i+1, n, w, v, curr_w + w[i], target, special, dp_arr);
    } 

    dp_arr[i][curr_w as usize] = ans1.max(ans2);
    dp_arr[i][curr_w as usize]
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n w
    let first = lines.next().expect("missing first line").unwrap();
    let mut first = first.split_whitespace();

    let n: usize = first.next().unwrap().parse().unwrap();
    let w: i64 = first.next().unwrap().parse().unwrap();

    // Line 2: the n weights.
    let mut weights: Vec<i64> = Vec::with_capacity(n);
    while weights.len() < n {
        let line = lines.next().expect("not enough weights").unwrap();
        weights.extend(
            line.split_whitespace()
                .map(|t| t.parse::<i64>().unwrap()),
        );
    }

    // Line 3: the n values.
    let mut values: Vec<i64> = Vec::with_capacity(n);
    while values.len() < n {
        let line = lines.next().expect("not enough values").unwrap();
        values.extend(
            line.split_whitespace()
                .map(|t| t.parse::<i64>().unwrap()),
        );
    }

    // Line 4: k
    let k_line = lines.next().expect("missing special item count").unwrap();
    let k: usize = k_line.trim().parse().unwrap();

    // Line 5 (only present when k > 0): the special item indices.
    let mut special: Vec<usize> = Vec::with_capacity(k);
    while special.len() < k {
        let line = lines.next().expect("not enough special indices").unwrap();
        special.extend(
            line.split_whitespace()
                .map(|t| t.parse::<usize>().unwrap()),
        );
    }

    let mut dp_arr: Vec<Vec<i64>> = vec![vec![-1;weights.iter().sum::<i64>() as usize + 1]; n];
    let ans = rob(0, n, &weights, &values, 0, w, &special, &mut dp_arr);
    if ans < 0 {
        println!("-1");
    } else  {
        println!("{ans}")
    }
}
