// B. Check Subset Sum
// https://codeforces.com/group/DNruwPkRNA/contest/736079/problem/B
//
// Input
//   Line 1: n s (1 <= n <= 200, 1 <= s <= 1e4)
//   Line 2: n integers a1 .. an (1 <= ai <= 200)
 
use std::io::{self, BufRead};

fn ks(i: usize, n:usize, weights: &Vec<u64>, curr_sum: usize, target_sum: usize, dp_arr: &mut Vec<Vec<i64>>) -> bool {
    if i == n {
        return curr_sum == target_sum;
    }
    
    if dp_arr[curr_sum][i] != -1 {
        return dp_arr[curr_sum][i] > 0;
    }

    //dont take current
    let a1 = ks(i+1, n, weights, curr_sum, target_sum, dp_arr);

    //take current
    let mut a2 = false;
    if curr_sum + weights[i] as usize <= target_sum {
        let new_sum = curr_sum + weights[i] as usize;
        a2 = ks(i+1, n, weights, new_sum, target_sum, dp_arr);
    }

    dp_arr[curr_sum][i] = if a1 || a2 {1} else {0};
    dp_arr[curr_sum][i] > 0 // value 0 -> false any other +ve -> true
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n s
    let first = lines.next().expect("missing first line").unwrap();
    let mut first = first.split_whitespace();

    let n: usize = first.next().unwrap().parse().unwrap();
    let s:usize = first.next().unwrap().parse().unwrap();

    // Line 2 (and any following lines, in case it wraps): the n values.
    let mut a: Vec<u64> = Vec::with_capacity(n);
    while a.len() < n {
        let line = lines.next().expect("not enough array values").unwrap();
        a.extend(
            line.split_whitespace()
                .map(|t| t.parse::<u64>().unwrap()),
        );
    }

    let mut dp_arr= vec![vec![-1; n]; s+1];
    let is_exist = ks(0, n, &a, 0, s, &mut dp_arr);
    if is_exist {println!("YES")} else {println!("NO")};
}
