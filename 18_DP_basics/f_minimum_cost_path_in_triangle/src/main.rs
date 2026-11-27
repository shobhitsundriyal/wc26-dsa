// F. Minimum Cost Path in Triangle
// https://codeforces.com/group/DNruwPkRNA/contest/735711/problem/F
//
// Input
//   Line 1: n (1 <= n <= 2000)
//   Next n lines: row i contains i integers (1 <= aij <= 1e9)

use std::io::{self, BufRead};

fn cost_tri (i: usize, j:usize, grid: &Vec<Vec<u64>>, n: usize, dp_grid: &mut Vec<Vec<u64>>) -> u64 {
    if i > n {
        return u64::MAX;
    }
    if i == n {
        return grid[i][j];
    }
    if dp_grid[i][j] != 0 {
        return dp_grid[i][j];
    }

    let go_down = grid[i][j].saturating_add(cost_tri(i+1, j, grid, n, dp_grid));
    let go_diag = grid[i][j].saturating_add(cost_tri(i+1, j+1, grid, n, dp_grid));

    dp_grid[i][j] = go_down.min(go_diag);
    dp_grid[i][j]
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n
    let first = lines.next().expect("missing first line").unwrap();
    let n: usize = first.trim().parse().unwrap();

    // Next n lines (flattened): 1 + 2 + ... + n values.
    let total = n * (n + 1) / 2;
    let mut values: Vec<u64> = Vec::with_capacity(total);
    while values.len() < total {
        let line = lines.next().expect("not enough triangle values").unwrap();
        values.extend(
            line.split_whitespace()
                .map(|t| t.parse::<u64>().unwrap()),
        );
    }

    let mut triangle: Vec<Vec<u64>> = Vec::with_capacity(n);
    let mut start = 0;
    for row_len in 1..=n {
        triangle.push(values[start..start + row_len].to_vec());
        start += row_len;
    }
    let mut dp_grid = vec![vec![0;n];n];
    println!("{}", cost_tri(0, 0, &triangle, n-1, &mut dp_grid));
}
