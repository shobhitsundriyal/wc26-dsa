// M. N - Queens
// https://codeforces.com/group/DNruwPkRNA/contest/733753/problem/M
//
// Input
//   Line 1: n (1 <= n <= 10)
//
// Output
//   Line 1: k -- number of valid configurations
//   Then each configuration as n lines of n characters
//   ('Q' = queen, '.' = empty), with a blank line between
//   consecutive configurations.
//   Configurations may be printed in any order.

use std::{io::{self, BufRead}};

fn can_place(board: &Vec<Vec<char>>, row: usize, col: usize, n: usize) -> bool {
    let result = true;
    // //same col check
    // for i in 0..col {
    //     if board[row][i] == 'Q' {
    //         return false
    //     }
    // }
    // // left diagonal check
    // let mut i = row-1;
    // let mut j = col-1;
    // while i>0 && j>0 {
    //     if board[i][j] == 'Q' {
    //         return false;
    //     }
    //     i-=1;
    //     j-=1;
    // }
    // // right diagonal check
    // i = row-1;
    // j=col-1;
    // while i>0 && j<n {
    //     if board[i][j] == 'Q' {
    //         return false;
    //     }
    //     i-=1;
    //     j+=1;
    // }

    //compressed version
    for dy in -1isize..=1 {
        let dx = -1isize;

        let mut i=row as isize + dx;
        let mut j=col as isize + dy;

        while i>=0 && j>=0 && j<n as isize {
            if board[i as usize][j as usize] == 'Q' {
                return false;
            }
            i += dx;
            j += dy;
        }
    }


    result
}

fn solve(
    row: usize,
    n: usize,
    board: &mut Vec<Vec<char>>,
    ans: &mut Vec<Vec<Vec<char>>>,
) {
    if row == n {
        ans.push(board.clone());
        return;
    }

    for col in 0..n {
        if can_place(board, row, col, n) {
            board[row][col] = 'Q';
            solve(row+1, n, board, ans);
            board[row][col] = '.';
        }
    }
}

#[allow(unused_variables, unused_mut)]
fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n
    let first = lines.next().expect("missing first line").unwrap();
    let n: usize = first.trim().parse().unwrap();

    let mut cols: Vec<bool> = vec![false; n];
    let mut diag1: Vec<bool> = vec![false; 2 * n - 1];
    let mut diag2: Vec<bool> = vec![false; 2 * n - 1];
    let mut board: Vec<Vec<char>> = vec![vec!['.'; n]; n];
    let mut ans: Vec<Vec<Vec<char>>> = vec![];

    // TODO: call solve(0, n, &mut cols, &mut diag1, &mut diag2, &mut board, &mut ans);
    solve(0, n, &mut board, &mut ans);
    println!("{}", ans.len());
    ans.iter().enumerate().for_each(|(i, config)| {
        if i > 0 {
            println!();
        }
        config.iter().for_each(|row| {
            let line: String = row.iter().collect();
            println!("{line}");
        });
    });
}
