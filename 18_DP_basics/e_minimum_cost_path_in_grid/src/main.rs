// E. Minimum Cost Path in Grid
// https://codeforces.com/group/DNruwPkRNA/contest/735711/problem/E
//
// Input
//   Line 1: n m (1 <= n * m <= 1e6)
//   Next n lines: m integers each (1 <= aij <= 1e9)

use std::{io::{self, BufRead}, vec};
fn cost_grid (i: usize, j:usize, grid: &Vec<Vec<u64>>, n: usize, m:usize, dp_grid: &mut Vec<Vec<u64>>) -> u64 {
    if i > n || j > m {
        return u64::MAX;
    }
    if i == n && j==m {
        return grid[i][j];
    }
    if dp_grid[i][j] != 0 {
        return dp_grid[i][j];
    }

    let go_down = grid[i][j].saturating_add(cost_grid(i+1, j, grid, n, m, dp_grid));
    let go_right = grid[i][j].saturating_add(cost_grid(i, j+1, grid, n, m, dp_grid));

    dp_grid[i][j] = go_down.min(go_right);
    dp_grid[i][j]
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n m
    let first = lines.next().expect("missing first line").unwrap();
    let mut first = first.split_whitespace();

    let n: usize = first.next().unwrap().parse().unwrap();
    let m: usize = first.next().unwrap().parse().unwrap();

    // Next n lines: the grid.
    let mut cells: Vec<u64> = Vec::with_capacity(n * m);
    while cells.len() < n * m {
        let line = lines.next().expect("not enough grid cells").unwrap();
        cells.extend(
            line.split_whitespace()
                .map(|t| t.parse::<u64>().unwrap()),
        );
    }

    let grid: Vec<Vec<u64>> = cells.chunks(m).map(|row| row.to_vec()).collect();

    let mut dp_grid = vec![vec![0;m];n];

    let cost = cost_grid(0, 0, &grid, n-1, m-1, &mut dp_grid);
    println!("{cost}");
    // println!("{:?}", dp_grid);
}
