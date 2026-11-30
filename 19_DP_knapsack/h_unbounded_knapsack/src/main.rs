// H. Unbounded Knapsack
// https://codeforces.com/group/DNruwPkRNA/contest/736079/problem/H
//
// Input
//   Line 1: n w (1 <= n <= 1000, 1 <= w <= 1000)
//   Line 2: n integers val1 .. valn (1 <= vali <= 100)
//   Line 3: n integers wt1 .. wtn (1 <= wti <= 100)

use std::io::{self, BufRead};

fn ks(i: usize, n:usize, weights: &Vec<i64>, values: &Vec<i64>,curr_weight: usize, max_weight: usize, dp_arr: &mut Vec<Vec<i64>>) -> i64 {
    if i == n {
        return 0;
    }
    if dp_arr[curr_weight][i] != -1 {
        return dp_arr[curr_weight][i];
    }

    //dont take current
    let a1 = ks(i+1, n, weights, values, curr_weight, max_weight, dp_arr);

    //take current
    let mut a2 = 0;
    if curr_weight + weights[i] as usize <= max_weight {
        let new_weight = curr_weight + weights[i] as usize;
        a2 = values[i] + ks(i, n, weights, values, new_weight, max_weight, dp_arr);
    }

    dp_arr[curr_weight][i] = a1.max(a2);
    dp_arr[curr_weight][i]
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n w
    let first = lines.next().expect("missing first line").unwrap();
    let mut first = first.split_whitespace();

    let n: usize = first.next().unwrap().parse().unwrap();
    let w: usize = first.next().unwrap().parse().unwrap();

    // Line 2: the n values.
    let mut values: Vec<i64> = Vec::with_capacity(n);
    while values.len() < n {
        let line = lines.next().expect("not enough values").unwrap();
        values.extend(
            line.split_whitespace()
                .map(|t| t.parse::<i64>().unwrap()),
        );
    }

    // Line 3: the n weights.
    let mut weights: Vec<i64> = Vec::with_capacity(n);
    while weights.len() < n {
        let line = lines.next().expect("not enough weights").unwrap();
        weights.extend(
            line.split_whitespace()
                .map(|t| t.parse::<i64>().unwrap()),
        );
    }

    let mut dp_arr = vec![vec![-1;n]; w+1];
    println!("{}", ks(0, n, &weights, &values, 0, w, &mut dp_arr))
}
