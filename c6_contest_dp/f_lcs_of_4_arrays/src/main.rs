// F. LCS of 4 Arrays
// https://codeforces.com/group/DNruwPkRNA/contest/737056/problem/F
//
// Input
//   Line 1: n (1 <= n <= 50)
//   Line 2: n integers a1 .. an (1 <= ai <= 100)
//   Line 3: n integers b1 .. bn (1 <= bi <= 100)
//   Line 4: n integers c1 .. cn (1 <= ci <= 100)
//   Line 5: n integers d1 .. dn (1 <= di <= 100)

use std::io::{self, BufRead};

fn lcs(i:usize, j:usize, k:usize, l:usize, n: usize, aa: &Vec<Vec<i64>>, dp_arr: &mut Vec<Vec<Vec<Vec<i64>>>>) -> i64 {
    if i == n || j==n || k==n || l==n {
        return 0;
    }

    if dp_arr[i][j][k][l] != -1 {
        return dp_arr[i][j][k][l];
    }

    let mut ans = 0;

    if aa[0][i] == aa[1][j] && aa[1][j] == aa[2][k] && aa[2][k] == aa[3][l] {
        ans = 1 + lcs(i+1, j+1, k+1, l+1, n, aa, dp_arr);
    } else {
        let a1 = lcs(i+1, j, k, l, n, aa, dp_arr);
        let a2 = lcs(i, j+1, k, l, n, aa, dp_arr);
        let a3 = lcs(i, j, k+1, l, n, aa, dp_arr);
        let a4 = lcs(i, j, k, l+1, n, aa, dp_arr);
        ans = a1.max(a2).max(a3).max(a4);
    }
    dp_arr[i][j][k][l] = ans;
    dp_arr[i][j][k][l]
    // 0
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n
    let first = lines.next().expect("missing first line").unwrap();
    let n: usize = first.trim().parse().unwrap();

    let mut arrays: Vec<Vec<i64>> = Vec::with_capacity(4);
    for _ in 0..4 {
        let mut a: Vec<i64> = Vec::with_capacity(n);
        while a.len() < n {
            let line = lines.next().expect("not enough array values").unwrap();
            a.extend(
                line.split_whitespace()
                    .map(|t| t.parse::<i64>().unwrap()),
            );
        }
        arrays.push(a);
    }

    let mut dp_arr = vec![vec![vec![vec![-1; n];n];n];n];
    println!("{}", lcs(0, 0, 0, 0, n, &arrays, &mut dp_arr))
}
