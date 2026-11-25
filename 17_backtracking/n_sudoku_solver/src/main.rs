// N. Sudoku Solver
// https://codeforces.com/group/DNruwPkRNA/contest/733753/problem/N
//
// Input
//   Nine lines, each containing 9 characters.
//   Each character is a digit 1..9 (filled cell) or '.' (empty cell).
//   It is guaranteed that the puzzle has a unique valid solution.
//
// Output
//   Print the completed Sudoku board: 9 lines, each with 9 digits.

use std::io::{self, BufRead};

#[allow(unused_variables, dead_code)]
fn is_valid(board: &Vec<Vec<char>>, i: usize, j: usize, digit: char) -> bool {
    // TODO: check the row, the column and the 3x3 subgrid.

    //check row and col
    for k in 0..9 {
        if k!=i && board[k][j] == digit {
            return false;
        }
        if k!=j && board[i][k] == digit {
            return false;
        }
    }
    let mut start_x = i - i%3;
    let mut start_y = j - j%3;
    let end_x = start_x + 2; 
    let end_y = start_y + 2;
    for x in start_x..=end_x {
        for y in start_y..=end_y {
            if board[x][y] == digit {
                return false;
            }
        }
    } 

    true
}

#[allow(unused_variables, dead_code)]
fn solve(board: &mut Vec<Vec<char>>, i: usize, j:usize) {
    if i == 9 {
        board.iter().for_each(|col| {
            col.iter().for_each(|e| print!("{e}"));
            println!();
        });
        return;
    }
    if j == 9 {
        solve(board, i+1, 0);
        return;
    }

    if board[i][j] != '.' {
        solve(board, i, j+1);
    } else {
       
        for el in '1'..='9' {
            if is_valid(board, i, j, el) {
                board[i][j] = el;
                solve(board, i, j+1);
                board[i][j] = '.';
            }
        }
    }
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Nine lines: the board.
    let mut board: Vec<Vec<char>> = Vec::with_capacity(9);
    while board.len() < 9 {
        let line = lines.next().expect("missing board line").unwrap();
        board.push(line.trim().chars().collect());
    }

    solve(&mut board, 0, 0);
}
