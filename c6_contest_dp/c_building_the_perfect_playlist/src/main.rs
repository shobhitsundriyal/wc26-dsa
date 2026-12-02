// C. Building the Perfect Playlist
// https://codeforces.com/group/DNruwPkRNA/contest/737056/problem/C
//
// Input
//   Line 1: r (1 <= r <= 1000)
//   Next r lines: row i contains i integers
//   (-1e9 <= aij <= 1e9, total elements <= 5e5)

use std::io::{self, BufRead};

const n_infinite: i64 = i64::MIN;

fn playlist(i: usize, j: usize, n: usize, a: &Vec<Vec<i64>>, dp_arr: &mut Vec<Vec<i64>>) -> i64{
    if i == n || j > i{
        return n_infinite;
    }
    if i == n-1{
        return a[i][j];
    }

    if dp_arr[i][j] != n_infinite {
        return dp_arr[i][j];
    }

    let ans1 = a[i][j] + playlist(i+1, j, n, a, dp_arr); 

    let ans2 = a[i][j] + playlist(i+1, j+1, n, a, dp_arr);

    let ans3 = if j != 0 {a[i][j] + playlist(i+1, j-1, n, a, dp_arr)} else {n_infinite};

    dp_arr[i][j] = (ans1.max(ans2)).max(ans3);
    dp_arr[i][j]
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: r
    let first = lines.next().expect("missing first line").unwrap();
    let r: usize = first.trim().parse().unwrap();

    // Next r lines (flattened): 1 + 2 + ... + r values.
    let total = r * (r + 1) / 2;
    let mut values: Vec<i64> = Vec::with_capacity(total);
    while values.len() < total {
        let line = lines.next().expect("not enough triangle values").unwrap();
        values.extend(
            line.split_whitespace()
                .map(|t| t.parse::<i64>().unwrap()),
        );
    }

    let mut triangle: Vec<Vec<i64>> = Vec::with_capacity(r);
    let mut start = 0;
    for row_len in 1..=r {
        triangle.push(values[start..start + row_len].to_vec());
        start += row_len;
    }

    let mut dp_arr = vec![vec![n_infinite;r+1];r+1];
    println!("{}", playlist(0, 0, r, &triangle, &mut dp_arr))
}
