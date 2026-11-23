// I. Combination Sum
// https://codeforces.com/group/DNruwPkRNA/contest/733753/problem/I
//
// Input
//   Line 1: n target (1 <= n <= 30, 1 <= target <= 40)
//   Line 2: n distinct integers c1 .. cn (2 <= ci <= 40)

use std::io::{self, BufRead};

fn combination_sum(i: usize, n: usize, arr: &Vec<i64>, curr: &mut Vec<i64>, curr_sum: i64, target_sum: i64, ans: &mut Vec<Vec<i64>>) {
    let mut curr_sum = curr_sum;
    if i==n || curr_sum > target_sum {
        return;
    }
    if curr_sum == target_sum{
        ans.push(curr.clone());
        return;
    }

    curr.push(arr[i]);
    curr_sum += arr[i];
    combination_sum(i, n, arr, curr, curr_sum, target_sum, ans);
    curr_sum -= arr[i];
    curr.pop();

    combination_sum(i + 1, n, arr, curr, curr_sum, target_sum, ans);
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n target
    let first = lines.next().expect("missing first line").unwrap();
    let mut first = first.split_whitespace();

    let n: usize = first.next().unwrap().parse().unwrap();
    let target: i64 = first.next().unwrap().parse().unwrap();

    // Line 2 (and any following lines, in case it wraps): the n candidates.
    let mut candidates: Vec<i64> = Vec::with_capacity(n);
    while candidates.len() < n {
        let line = lines.next().expect("not enough candidates").unwrap();
        candidates.extend(
            line.split_whitespace()
                .map(|t| t.parse::<i64>().unwrap()),
        );
    }

    let mut curr: Vec<i64> = vec![];
    let mut ans: Vec<Vec<i64>> = vec![];

    combination_sum(0, n, &candidates, &mut curr, 0, target, &mut ans);

    println!("{}", ans.len());
    ans.iter().for_each(|curr_ans| {
        print!("{} ", curr_ans.len());
        curr_ans.iter().for_each(|e| {
            print!("{e} ");
        });
        println!();
    });
}
